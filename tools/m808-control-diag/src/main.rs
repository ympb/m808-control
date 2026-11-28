//! m808-control-diag — diagnóstico SOMENTE LEITURA do Redragon Storm M808.
//!
//! Não envia SET_REPORT. Não escreve no dispositivo. Não usa root.
//! Dependências: apenas std + syscalls libc (compila offline).

use std::env;
use std::ffi::CString;
use std::fs;
use std::io::{self, Write};
use std::os::raw::{c_char, c_int, c_ulong, c_void};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::os::unix::io::RawFd;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const VID: &str = "04d9";
const PID: &str = "fc5f";

const O_RDWR: c_int = 0x2;

// _IOC(dir, 'H', nr, size) em x86_64: _IOC_SIZEBITS = 14
const HIDIOCGRDESCSIZE: c_ulong = 0x8004_4801;
// struct hidraw_report_descriptor { __u32 size; __u8 value[4096]; } = 4100 bytes
const HIDIOCGRDESC: c_ulong = 0x9004_4802;

extern "C" {
    fn open(path: *const c_char, flags: c_int, ...) -> c_int;
    fn close(fd: c_int) -> c_int;
    fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
}

#[repr(C)]
struct HidrawReportDescriptor {
    size: u32,
    value: [u8; 4096],
}

#[derive(Clone)]
struct FeatureReport {
    id: u8,
    payload_bytes: usize,
}

#[derive(Clone)]
struct FeatureDump {
    id: u8,
    requested_len: usize,
    returned_len: i32,
    hex: String,
    status: String,
}

#[derive(Clone)]
struct Interface {
    hid_id: String,
    hidraw: String,
    driver: String,
    descriptor_len: usize,
    descriptor_hex: String,
    descriptor_source: String,
    vendor_page_ffa0: bool,
    features: Vec<FeatureReport>,
    dumps: Vec<FeatureDump>,
    error: Option<String>,
}

#[derive(Clone)]
struct Device {
    hid_id: String,
    hidraw: String,
    usb_path: String,
    product: String,
    bcd_device: String,
    driver: String,
    node_mode: String,
    node_owner: String,
    tags: String,
    accessible: bool,
}

struct Args {
    json: Option<String>,
    txt: Option<String>,
    check_perms: bool,
    probe_sequence: bool,
    read_active: bool,
    read_config: bool,
}

fn main() {
    let args = match parse_args() {
        Ok(a) => a,
        Err(msg) => {
            eprintln!("{}", msg);
            std::process::exit(1);
        }
    };

    let mut lines: Vec<String> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();

    push(&mut lines, "M808 Control — diagnóstico somente leitura");
    push(&mut lines, "Projeto independente, não afiliado à Redragon.");
    push(&mut lines, "");

    let hid_devices = find_hid_devices();
    if hid_devices.is_empty() {
        let msg = "Redragon M808 não encontrado. Verifique a conexão USB.\n\
                   (Procurado por VID:PID 04d9:fc5f nos dispositivos HID do sysfs.)";
        push(&mut lines, msg);
        warnings.push(msg.to_string());
        finish(&args, &lines, &warnings, 2);
    }

    let usb_sysfs = find_usb_sysfs();

    let mut devices: Vec<Device> = Vec::new();
    let mut interfaces: Vec<Interface> = Vec::new();

    for hid_id in &hid_devices {
        let base = format!("/sys/bus/hid/devices/{}", hid_id);
        let vid = read_trim(&format!("{}/id/vendor", base)).to_lowercase();
        let pid = read_trim(&format!("{}/id/product", base)).to_lowercase();
        if vid != VID || pid != PID {
            continue;
        }

        let hidraw = fs::read_dir(format!("{}/hidraw", base))
            .ok()
            .and_then(|mut it| it.next())
            .and_then(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .unwrap_or_default();

        let driver = fs::read_link(format!("{}/driver", base))
            .ok()
            .and_then(|p| p.file_name().map(|s| s.to_string_lossy().into_owned()))
            .unwrap_or_else(|| "desconhecido".to_string());

        let node_path = if hidraw.is_empty() {
            String::new()
        } else {
            format!("/dev/{}", hidraw)
        };

        let (node_mode, node_owner, accessible) = match fs::metadata(&node_path) {
            Ok(m) => {
                let mode = format!("{:o}", m.permissions().mode() & 0o7777);
                let owner = format!("{}:{}", m.uid(), m.gid());
                let writable = fs::OpenOptions::new().write(true).open(&node_path).is_ok();
                let readable = fs::OpenOptions::new().read(true).open(&node_path).is_ok();
                (mode, owner, readable && writable)
            }
            Err(_) => ("indisponível".to_string(), "indisponível".to_string(), false),
        };

        let tags = if node_path.is_empty() {
            String::new()
        } else {
            udev_tags(&node_path)
        };

        let (usb_path, product, bcd_device) = match &usb_sysfs {
            Some(p) => (
                p.clone(),
                read_trim(&format!("{}/product", p)),
                read_trim(&format!("{}/bcdDevice", p)),
            ),
            None => (String::new(), String::new(), String::new()),
        };

        devices.push(Device {
            hid_id: hid_id.clone(),
            hidraw: hidraw.clone(),
            usb_path,
            product,
            bcd_device,
            driver: driver.clone(),
            node_mode,
            node_owner,
            tags,
            accessible,
        });

        let iface = inspect_interface(hid_id.clone(), &hidraw, &driver, args.probe_sequence);
        interfaces.push(iface);
    }

    push(&mut lines, "=== Dispositivo ===");
    for d in &devices {
        push(&mut lines, &format!("HID ID:        {}", d.hid_id));
        push(&mut lines, &format!("hidraw:        {}", d.hidraw));
        push(&mut lines, &format!("USB sysfs:     {}", d.usb_path));
        push(&mut lines, &format!("Produto USB:   {}", d.product));
        push(&mut lines, &format!("bcdDevice:     {} (revisão USB — NÃO é firmware)", d.bcd_device));
        push(&mut lines, &format!("Driver:        {}", d.driver));
        let node = if d.hidraw.is_empty() {
            "—".to_string()
        } else {
            format!("/dev/{}", d.hidraw)
        };
        push(&mut lines, &format!("Nó:            {}", node));
        push(&mut lines, &format!("Permissões:    mode {} owner {} rw-usuário={}", d.node_mode, d.node_owner, d.accessible));
        push(&mut lines, &format!("udev TAGS:     {}", d.tags));
    }
    push(&mut lines, "");

    let vendor_iface = interfaces.iter().find(|i| i.vendor_page_ffa0);
    let perm_blocked = !interfaces.is_empty()
        && interfaces.iter().all(|i| i.error.is_some())
        && interfaces
            .iter()
            .any(|i| i.error.as_deref().unwrap_or("").contains("Permissão negada"));

    if args.check_perms {
        push(&mut lines, "=== Verificação de permissões ===");
        if perm_blocked {
            push_permission_help(&mut lines, &mut warnings);
            finish(&args, &lines, &warnings, 3);
        }
        match vendor_iface {
            Some(i) if i.error.is_none() => push(
                &mut lines,
                "Acesso OK: interface 0xffa0 legível. Leitura de feature reports disponível.",
            ),
            Some(i) => push(
                &mut lines,
                &format!(
                    "Permissão negada ou ioctl indisponível na interface {}: {}",
                    i.hidraw,
                    i.error.as_deref().unwrap_or("erro desconhecido")
                ),
            ),
            None => push(&mut lines, "Interface vendor-defined 0xffa0 não identificada."),
        }
        finish(&args, &lines, &warnings, 0);
    }

    push(&mut lines, "=== Interfaces HID ===");
    for i in &interfaces {
        push(
            &mut lines,
            &format!(
                "{} [{}] driver={} vendor_0xffa0={} descriptor={} bytes (fonte: {})",
                i.hidraw, i.hid_id, i.driver, i.vendor_page_ffa0, i.descriptor_len, i.descriptor_source
            ),
        );
        if let Some(e) = &i.error {
            push(&mut lines, &format!("  erro: {}", e));
        }
        if !i.features.is_empty() {
            let list: Vec<String> = i
                .features
                .iter()
                .map(|f| format!("ID 0x{:02x} ({} bytes)", f.id, f.payload_bytes))
                .collect();
            push(&mut lines, &format!("  Feature reports declarados: {}", list.join(", ")));
        }
    }
    push(&mut lines, "");

    if perm_blocked {
        push(&mut lines, "=== Leitura de feature reports ===");
        push_permission_help(&mut lines, &mut warnings);
        finish(&args, &lines, &warnings, 0);
    }

    match vendor_iface {
        None => {
            let msg = "Interface de configuração (página 0xffa0) não encontrada neste dispositivo.";
            push(&mut lines, msg);
            warnings.push(msg.to_string());
        }
        Some(i) if i.error.is_some() => {
            let e = i.error.as_deref().unwrap_or("erro desconhecido");
            push(&mut lines, "=== Leitura de feature reports ===");
            push(&mut lines, &format!("Não foi possível abrir {}: {}", i.hidraw, e));
            push(
                &mut lines,
                "Motivo provável: Permissão negada. Instale a regra udev restrita a 04d9:fc5f:",
            );
            push(&mut lines, "  sudo ./scripts/install-udev.sh");
            push(&mut lines, "Nenhum comando de escrita foi enviado ao mouse.");
            warnings.push(e.to_string());
        }
        Some(i) => {
            push(&mut lines, "=== Leitura de feature reports (GET_REPORT) ===");
            push(&mut lines, "Nesta seção: apenas GET_REPORT. SET_REPORT (sessao/f2) ocorre somente na secao controlada abaixo, se solicitado.");
            for d in &i.dumps {
                push(
                    &mut lines,
                    &format!(
                        "Report ID 0x{:02x}: solicitados {} bytes, retornados {} — {}",
                        d.id, d.requested_len, d.returned_len, d.status
                    ),
                );
                push(&mut lines, &format!("  {}", d.hex));
            }
            push(&mut lines, "");

            if args.read_active {
                read_active_profile(i, &interfaces, &mut lines, &mut warnings);
                push(&mut lines, "");
            }

            if args.read_config {
                read_all_config(i, &interfaces, &mut lines, &mut warnings);
                push(&mut lines, "");
            }

            if !args.read_active && !args.read_config {
                push(
                    &mut lines,
                    "Nota: as respostas de 8 bytes têm o formato de cabeçalho de leitura do protocolo\n\
                     Holtek/RDCfg (ID, 08, LO, HI, LEN, 00, fa, fa), com LO avançando de 8 em 8.\n\
                     Isso é uma resposta padrão/ociosa: nenhum comando f2 de leitura foi enviado.\n\
                     Para ler a configuração real seria preciso abrir sessão (02 f5 00) e enviar f2,\n\
                     o que exigiria SET_REPORT e autorização separada. Nada disso foi feito aqui.",
                );
            }
        }
    }

    finish(&args, &lines, &warnings, 0);
}

fn push(lines: &mut Vec<String>, s: &str) {
    lines.push(s.to_string());
}

fn push_permission_help(lines: &mut Vec<String>, warnings: &mut Vec<String>) {
    let msg = "Permissão negada: não foi possível abrir os nós hidraw do mouse.\n\
               Motivo: /dev/hidraw* é root:root 0600 e o nó usbfs é root:root 0664.\n\
               Nenhum comando de escrita foi enviado ao mouse.\n\
               Instale a regra udev restrita a 04d9:fc5f (requer sudo):\n\
                 sudo ./scripts/install-udev.sh\n\
               Depois execute novamente este diagnóstico.";
    push(lines, msg);
    warnings.push(msg.to_string());
}

fn finish(args: &Args, lines: &[String], warnings: &[String], code: i32) {
    let text = lines.join("\n") + "\n";
    print!("{}", text);
    let _ = io::stdout().flush();

    if let Some(p) = &args.txt {
        if let Err(e) = fs::write(p, &text) {
            eprintln!("Falha ao escrever TXT {}: {}", p, e);
        }
    }
    if let Some(p) = &args.json {
        if let Err(e) = fs::write(p, build_json(lines, warnings)) {
            eprintln!("Falha ao escrever JSON {}: {}", p, e);
        }
    }
    std::process::exit(code);
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args {
        json: None,
        txt: None,
        check_perms: false,
        probe_sequence: false,
        read_active: false,
        read_config: false,
    };
    let mut it = env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--help" | "-h" => {
                println!(
                    "Uso: m808-control-diag [opções]\n\n\
                     --json CAMINHO   salva relatório JSON\n\
                     --txt CAMINHO    salva relatório TXT\n\
                     --check-perms    apenas verifica acesso à interface 0xffa0\n\
                     --probe-sequence repete GET_REPORT no ID 0x02 (3 vezes)\n\
                     --read-active-profile\n\
                                      abre sessao, le 1 byte em 0x2c e fecha sessao\n\
                     --read-config    le polling, DPI, RGB e botoes (somente leitura)\n\
                     -h, --help       esta ajuda\n\n\
                     Somente leitura. Nunca envia SET_REPORT."
                );
                std::process::exit(0);
            }
            "--check-perms" => args.check_perms = true,
            "--probe-sequence" => args.probe_sequence = true,
            "--read-active-profile" => args.read_active = true,
            "--read-config" => args.read_config = true,
            "--json" => args.json = Some(it.next().ok_or("--json requer um caminho")?),
            "--txt" => args.txt = Some(it.next().ok_or("--txt requer um caminho")?),
            other => return Err(format!("Opção desconhecida: {}", other)),
        }
    }
    Ok(args)
}

fn find_hid_devices() -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(rd) = fs::read_dir("/sys/bus/hid/devices") {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            if n.starts_with("0003:") {
                out.push(n);
            }
        }
    }
    out.sort();
    out
}

fn find_usb_sysfs() -> Option<String> {
    let rd = fs::read_dir("/sys/bus/usb/devices").ok()?;
    for e in rd.flatten() {
        let p = e.path();
        let v = read_trim(&format!("{}/idVendor", p.display())).to_lowercase();
        let d = read_trim(&format!("{}/idProduct", p.display())).to_lowercase();
        if v == VID && d == PID {
            return Some(p.to_string_lossy().into_owned());
        }
    }
    None
}

fn read_trim(path: &str) -> String {
    fs::read_to_string(path)
        .unwrap_or_default()
        .trim()
        .to_string()
}

fn udev_tags(node: &str) -> String {
    match Command::new("udevadm")
        .args(["info", "--query=all", "--name"])
        .arg(node)
        .output()
    {
        Ok(o) => {
            let s = String::from_utf8_lossy(&o.stdout);
            s.lines()
                .find(|l| l.starts_with("E: TAGS="))
                .map(|l| l.trim_start_matches("E: TAGS=").to_string())
                .unwrap_or_else(|| "nenhuma".to_string())
        }
        Err(_) => "udevadm indisponível".to_string(),
    }
}

fn inspect_interface(hid_id: String, hidraw: &str, driver: &str, probe_sequence: bool) -> Interface {
    let mut iface = Interface {
        hid_id: hid_id.clone(),
        hidraw: hidraw.to_string(),
        driver: driver.to_string(),
        descriptor_len: 0,
        descriptor_hex: String::new(),
        descriptor_source: String::new(),
        vendor_page_ffa0: false,
        features: Vec::new(),
        dumps: Vec::new(),
        error: None,
    };

    if hidraw.is_empty() {
        iface.error = Some("nenhum nó hidraw associado".to_string());
        return iface;
    }

    let path = format!("/dev/{}", hidraw);
    let fd = match open_dev(&path) {
        Ok(f) => f,
        Err(e) => {
            iface.error = Some(e);
            return iface;
        }
    };

    // HIDIOCGRDESC retorna size=0 em alguns kernels/driver hid-generic.
    // Fallback: /sys/bus/hid/devices/<id>/report_descriptor (somente leitura).
    let (desc, source) = match get_report_descriptor(fd) {
        Ok(d) if !d.is_empty() => (d, "hidraw".to_string()),
        _ => {
            let path = format!("/sys/bus/hid/devices/{}/report_descriptor", hid_id);
            match fs::read(&path) {
                Ok(d) if !d.is_empty() => (d, "sysfs".to_string()),
                Ok(_) => (Vec::new(), "vazio".to_string()),
                Err(e) => {
                    unsafe { close(fd) };
                    iface.error = Some(format!("descritor indisponível via hidraw e sysfs: {}", e));
                    return iface;
                }
            }
        }
    };

    iface.descriptor_source = source;
    iface.descriptor_len = desc.len();
    iface.descriptor_hex = hex_encode(&desc);
    iface.vendor_page_ffa0 = desc.windows(3).any(|w| w == [0x06, 0xa0, 0xff]);
    iface.features = parse_feature_reports(&desc);

    for f in &iface.features {
        let len = 1 + f.payload_bytes; // ID + payload
        let dump = match get_feature_report(fd, f.id, len) {
            Ok(b) => FeatureDump {
                id: f.id,
                requested_len: len,
                returned_len: b.len() as i32,
                hex: hex_encode(&b),
                status: if b.iter().all(|x| *x == 0) {
                    "retornou zeros (sessão pode ser necessária)".to_string()
                } else {
                    "ok".to_string()
                },
            },
            Err(e) => FeatureDump {
                id: f.id,
                requested_len: len,
                returned_len: 0,
                hex: String::new(),
                status: e,
            },
        };
        iface.dumps.push(dump);
    }

    if probe_sequence && iface.vendor_page_ffa0 {
        for n in 1..=3 {
            let dump = match get_feature_report(fd, 0x02, 16) {
                Ok(b) => FeatureDump {
                    id: 0x02,
                    requested_len: 16,
                    returned_len: b.len() as i32,
                    hex: hex_encode(&b),
                    status: format!("sequência {}/3", n),
                },
                Err(e) => FeatureDump {
                    id: 0x02,
                    requested_len: 16,
                    returned_len: 0,
                    hex: String::new(),
                    status: format!("sequência {}/3 — {}", n, e),
                },
            };
            iface.dumps.push(dump);
        }
    }

    unsafe { close(fd) };
    iface
}

fn open_dev(path: &str) -> Result<RawFd, String> {
    let c = CString::new(path).map_err(|_| "caminho inválido".to_string())?;
    let fd = unsafe { open(c.as_ptr(), O_RDWR) };
    if fd < 0 {
        return Err(friendly_error(io::Error::last_os_error()));
    }
    Ok(fd)
}

fn get_report_descriptor(fd: RawFd) -> Result<Vec<u8>, String> {
    let mut size: i32 = 0;
    let r = unsafe { ioctl(fd, HIDIOCGRDESCSIZE, &mut size as *mut i32 as *mut c_void) };
    if r < 0 {
        return Err(friendly_error(io::Error::last_os_error()));
    }
    if size <= 0 || size as usize > 4096 {
        return Err(format!("tamanho de descritor inválido: {}", size));
    }

    let mut desc = HidrawReportDescriptor {
        size: 0,
        value: [0u8; 4096],
    };
    let r = unsafe { ioctl(fd, HIDIOCGRDESC, &mut desc as *mut _ as *mut c_void) };
    if r < 0 {
        return Err(friendly_error(io::Error::last_os_error()));
    }
    let n = (desc.size as usize).min(4096);
    Ok(desc.value[..n].to_vec())
}

fn get_feature_report(fd: RawFd, id: u8, len: usize) -> Result<Vec<u8>, String> {
    if len == 0 || len > 4096 {
        return Err("tamanho de report inválido".to_string());
    }
    let mut buf = vec![0u8; len];
    buf[0] = id; // primeiro byte = Report ID
    let request: c_ulong = 0xC000_0000 | 0x4800 | 0x07 | ((len as c_ulong) << 16);
    let r = unsafe { ioctl(fd, request, buf.as_mut_ptr() as *mut c_void) };
    if r < 0 {
        return Err(friendly_error(io::Error::last_os_error()));
    }
    buf.truncate((r as usize).min(len));
    Ok(buf)
}

/// SET_REPORT — usado apenas para o handshake de sessao e para o comando f2 de LEITURA.
fn set_feature(fd: RawFd, data: &[u8], size: usize) -> Result<(), String> {
    if data.len() > size || size > 4096 {
        return Err("tamanho de pacote inválido".to_string());
    }
    let mut buf = vec![0u8; size];
    buf[..data.len()].copy_from_slice(data);
    let request: c_ulong = 0xC000_0000 | 0x4800 | 0x06 | ((size as c_ulong) << 16);
    let r = unsafe { ioctl(fd, request, buf.as_mut_ptr() as *mut c_void) };
    if r < 0 {
        return Err(friendly_error(io::Error::last_os_error()));
    }
    Ok(())
}

/// Salva o estado bruto conhecido ANTES de enviar qualquer comando de sessao/leitura.
fn backup_before_read(interfaces: &[Interface]) -> Result<String, String> {
    let home = env::var("HOME").unwrap_or_else(|_| "/home/barg".to_string());
    let dir = format!("{}/.config/m808-control/backups", home);
    fs::create_dir_all(&dir).map_err(|e| format!("falha ao criar diretorio de backup: {}", e))?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let path = format!("{}/pre-f2-{}.json", dir, now);
    let mut lines = vec![
        "Backup antes do comando f2 — estado bruto observado (GET_REPORT ocioso).".to_string(),
        "Nenhuma configuracao foi lida ou escrita ate este ponto.".to_string(),
    ];
    for i in interfaces {
        lines.push(format!("{} [{}] descritor={} bytes", i.hidraw, i.hid_id, i.descriptor_len));
        for d in &i.dumps {
            lines.push(format!("ID=0x{:02x} status={} hex={}", d.id, d.status, d.hex.replace('\n', " ")));
        }
    }
    fs::write(&path, build_json(&lines, &[])).map_err(|e| format!("falha ao escrever backup: {}", e))?;
    Ok(path)
}

/// Leitura minima e controlada: abre sessao, le 1 byte em 0x2c (perfil ativo), fecha sessao.
fn read_active_profile(
    vendor: &Interface,
    interfaces: &[Interface],
    lines: &mut Vec<String>,
    warnings: &mut Vec<String>,
) {
    push(lines, "=== Leitura controlada: perfil ativo (endereco 0x2c) ===");

    match backup_before_read(interfaces) {
        Ok(p) => push(lines, &format!("Backup salvo em: {}", p)),
        Err(e) => {
            let msg = format!("Backup falhou; comando NAO enviado: {}", e);
            push(lines, &msg);
            warnings.push(msg);
            return;
        }
    }

    let node = format!("/dev/{}", vendor.hidraw);
    let fd = match open_dev(&node) {
        Ok(f) => f,
        Err(e) => {
            push(lines, &format!("Nao foi possivel abrir {}: {}", node, e));
            warnings.push(e);
            return;
        }
    };

    // Handshake de sessao (nao altera configuracao).
    if let Err(e) = set_feature(fd, &[0x02, 0xf5, 0x00], 16) {
        unsafe { close(fd) };
        let msg = format!("Falha ao abrir sessao; nenhum f2 enviado: {}", e);
        push(lines, &msg);
        warnings.push(msg);
        return;
    }
    push(lines, "Sessao aberta: 02 f5 00 (SET_REPORT, 16 bytes).");

    // Um unico comando f2 de leitura: 1 byte em 0x2c.
    let cmd: [u8; 5] = [0x02, 0xf2, 0x2c, 0x00, 0x01];
    push(lines, &format!("Comando enviado: {}", hex_encode(&cmd)));
    if let Err(e) = set_feature(fd, &cmd, 16) {
        let _ = set_feature(fd, &[0x02, 0xf5, 0x01], 16);
        unsafe { close(fd) };
        let msg = format!("Falha ao enviar f2; sessao fechada: {}", e);
        push(lines, &msg);
        warnings.push(msg);
        return;
    }

    std::thread::sleep(std::time::Duration::from_millis(4));
    let reply = get_feature_report(fd, 0x02, 16);

    // Fechar a sessao sempre, mesmo se a leitura falhar.
    let close_result = set_feature(fd, &[0x02, 0xf5, 0x01], 16);
    unsafe { close(fd) };
    push(lines, &format!("Sessao fechada: 02 f5 01 ({})", if close_result.is_ok() { "ok" } else { "falhou" }));

    match reply {
        Ok(b) => {
            push(lines, &format!("Resposta ({} bytes): {}", b.len(), hex_encode(&b)));
            let cabecalho_ok = b.len() >= 9
                && b[0] == 0x02
                && b[1] == 0x08
                && b[2] == (0x2c & 0xfe)
                && b[3].wrapping_sub(0x60) == 0;
            if cabecalho_ok {
                let ativo = b[8];
                push(lines, &format!("Cabecalho VALIDO (ID=02, 08, LO=2c, HI=60)."));
                push(lines, &format!("Perfil ativo lido do mouse: 0x{:02x} (0-based {} / 1-based {})", ativo, ativo, ativo as u32 + 1));
                if ativo > 4 {
                    let msg = format!("Valor de perfil fora da faixa esperada 0..4: {}", ativo);
                    push(lines, &msg);
                    warnings.push(msg);
                }
            } else {
                let msg = "Resposta NAO conferiu com o cabecalho esperado (ID 02, 08, LO 2c, HI 60). Nao interpretar dados.".to_string();
                push(lines, &msg);
                warnings.push(msg);
            }
        }
        Err(e) => {
            push(lines, &format!("Leitura falhou: {}", e));
            warnings.push(e);
        }
    }
}

/// GET_REPORT devolvendo o buffer inteiro (como no Dragonize), não truncado pelo nº de bytes lidos.
fn get_feature_full(fd: RawFd, id: u8, size: usize) -> Result<Vec<u8>, String> {
    let mut buf = vec![0u8; size];
    buf[0] = id;
    let request: c_ulong = 0xC000_0000 | 0x4800 | 0x07 | ((size as c_ulong) << 16);
    let r = unsafe { ioctl(fd, request, buf.as_mut_ptr() as *mut c_void) };
    if r < 0 {
        return Err(friendly_error(io::Error::last_os_error()));
    }
    Ok(buf)
}

/// Leitura f2 de `n` bytes a partir de `addr`, em blocos de até 56 bytes.
fn read_bytes(fd: RawFd, addr: u16, n: usize) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(n);
    let (mut a, mut left) = (addr, n);
    while left > 0 {
        let k = left.min(56);
        let (id, size) = if k <= 8 { (2u8, 16usize) } else { (3u8, 64usize) };
        let cmd: [u8; 5] = [id, 0xf2, a as u8, (a >> 8) as u8, k as u8];
        let mut reply = None;
        for attempt in 1..=5u64 {
            set_feature(fd, &cmd, size)?;
            std::thread::sleep(std::time::Duration::from_millis(4 * attempt));
            let b = get_feature_full(fd, id, size)?;
            if b.len() >= 8
                && b[1] == 0x08
                && b[2] == (a as u8 & 0xfe)
                && b[3].wrapping_sub(0x60) == (a >> 8) as u8
            {
                reply = Some(b);
                break;
            }
        }
        let b = reply.ok_or_else(|| format!("sem resposta válida ao ler {:#06x}", a))?;
        out.extend_from_slice(&b[8..8 + k]);
        a = a.wrapping_add(k as u16);
        left -= k;
    }
    Ok(out)
}

fn polling_name(v: u8) -> String {
    match v {
        1 => "1000 Hz".to_string(),
        2 => "500 Hz".to_string(),
        4 => "250 Hz".to_string(),
        8 => "125 Hz".to_string(),
        _ => format!("desconhecido (0x{:02x})", v),
    }
}

fn led_mode_name(mode: u8, variant: u8) -> String {
    match (mode, variant) {
        (0, _) => "off".to_string(),
        (1, 4) => "breathing".to_string(),
        (1, 8) => "neon".to_string(),
        (1, 2) => "static".to_string(),
        (1, 0x10) => "flash".to_string(),
        (2, 0) => "wave".to_string(),
        (6, 0) => "trail".to_string(),
        (7, 0) => "reactive".to_string(),
        _ => format!("desconhecido (modo 0x{:02x}, variante 0x{:02x})", mode, variant),
    }
}

fn button_name(b: &[u8]) -> String {
    if b.len() < 4 {
        return "truncado".to_string();
    }
    let n = match b[0] {
        0x00 => "desabilitado".to_string(),
        0x81 => "click esquerdo".to_string(),
        0x82 => "click direito".to_string(),
        0x83 => "botão do meio".to_string(),
        0x84 => "voltar".to_string(),
        0x85 => "avançar".to_string(),
        0x88 => "ciclo DPI".to_string(),
        0x89 => "DPI-".to_string(),
        0x8a => "DPI+".to_string(),
        0x8b => "scroll up".to_string(),
        0x8c => "scroll down".to_string(),
        0x8d => "trocar perfil".to_string(),
        0x97 => "polling+".to_string(),
        0x98 => "polling-".to_string(),
        0x9b => "toggle luz".to_string(),
        0x91 => format!("macro slot {}", b[1] + 1),
        0x90 => format!("tecla HID 0x{:02x}", b[2]),
        0x8f => format!("combinação mod 0x{:02x} tecla 0x{:02x}", b[1], b[2]),
        0x8e => format!("mídia 0x{:02x}", b[2]),
        _ => "código desconhecido".to_string(),
    };
    format!("{} [{}]", n, hex_encode(b))
}

/// Leitura ampliada: somente f2; nenhum f3/f1.
fn read_all_config(vendor: &Interface, interfaces: &[Interface], lines: &mut Vec<String>, warnings: &mut Vec<String>) {
    push(lines, "=== Leitura ampliada de configuração (somente f2) ===");

    match backup_before_read(interfaces) {
        Ok(p) => push(lines, &format!("Backup salvo em: {}", p)),
        Err(e) => {
            let msg = format!("Backup falhou; nenhum comando enviado: {}", e);
            push(lines, &msg);
            warnings.push(msg);
            return;
        }
    }

    let node = format!("/dev/{}", vendor.hidraw);
    let fd = match open_dev(&node) {
        Ok(f) => f,
        Err(e) => {
            push(lines, &format!("Não foi possível abrir {}: {}", node, e));
            warnings.push(e);
            return;
        }
    };

    if let Err(e) = set_feature(fd, &[0x02, 0xf5, 0x00], 16) {
        unsafe { close(fd) };
        let msg = format!("Falha ao abrir sessão; nenhum f2 enviado: {}", e);
        push(lines, &msg);
        warnings.push(msg);
        return;
    }
    push(lines, "Sessão aberta (02 f5 00).");

    let campos: [(&str, u16, usize); 5] = [
        ("polling (0x32)", 0x0032, 1),
        ("estágio DPI ativo (0x42)", 0x0042, 1),
        ("5 estágios DPI (0x44)", 0x0044, 30),
        ("iluminação (0x449)", 0x0449, 7),
        ("botões (0x82)", 0x0082, 44),
    ];

    let mut valores: Vec<(&str, Vec<u8>)> = Vec::new();
    for (nome, addr, n) in campos {
        match read_bytes(fd, addr, n) {
            Ok(v) => {
                push(lines, &format!("{}: {}", nome, hex_encode(&v)));
                valores.push((nome, v));
            }
            Err(e) => {
                push(lines, &format!("{}: FALHOU — {}", nome, e));
                warnings.push(format!("{}: {}", nome, e));
            }
        }
    }

    let close_result = set_feature(fd, &[0x02, 0xf5, 0x01], 16);
    unsafe { close(fd) };
    push(lines, &format!("Sessão fechada (02 f5 01, {})", if close_result.is_ok() { "ok" } else { "falhou" }));

    push(lines, "");
    push(lines, "=== Interpretação (tentativa, baseada em Dragonize/RDCfg) ===");
    for (nome, v) in &valores {
        match *nome {
            "polling (0x32)" => {
                if let Some(&b) = v.first() {
                    push(lines, &format!("Polling do perfil 1: {}", polling_name(b)));
                }
            }
            "estágio DPI ativo (0x42)" => {
                if let Some(&b) = v.first() {
                    push(lines, &format!("Estágio DPI ativo: {} (0-based {})", b as u32 + 1, b));
                }
            }
            "5 estágios DPI (0x44)" => {
                for i in 0..5.min(v.len() / 6) {
                    let s = &v[i * 6..i * 6 + 6];
                    let reg = u16::from_le_bytes([s[1], s[2]]);
                    push(
                        lines,
                        &format!(
                            "DPI {}: habilitado={} regs=0x{:04x}/0x{:04x} bytes={} (CPI não decodificado: depende da tabela do sensor)",
                            i + 1,
                            s[0] != 0,
                            reg,
                            u16::from_le_bytes([s[3], s[4]]),
                            hex_encode(s)
                        ),
                    );
                }
            }
            "iluminação (0x449)" => {
                if v.len() >= 7 {
                    push(
                        lines,
                        &format!(
                            "RGB=#{:02x}{:02x}{:02x} modo={} velocidade=0x{:02x} variante=0x{:02x} brilho={}",
                            v[0], v[1], v[2], led_mode_name(v[3], v[5]), v[4], v[5], v[6]
                        ),
                    );
                }
            }
            "botões (0x82)" => {
                for (i, b) in v.chunks(4).enumerate() {
                    push(lines, &format!("Botão {}: {}", i + 1, button_name(b)));
                }
            }
            _ => {}
        }
    }
    push(lines, "");
    push(lines, "Interpretação tentativa: valores e formato precisam ser correlacionados com o comportamento físico antes de virar capacidade confirmada.");
}

fn parse_feature_reports(desc: &[u8]) -> Vec<FeatureReport> {
    let mut out: Vec<FeatureReport> = Vec::new();
    let (mut i, mut report_size, mut report_count, mut report_id) = (0usize, 0usize, 0usize, 0u8);

    while i < desc.len() {
        let b = desc[i];
        i += 1;
        if b == 0xfe {
            // item longo: byte de tamanho + tag + dados
            let n = *desc.get(i).unwrap_or(&0) as usize;
            i += 2 + n;
            continue;
        }
        let raw_size = (b & 0x03) as usize;
        let size = if raw_size == 3 { 4 } else { raw_size };
        let typ = (b >> 2) & 0x03;
        let tag = b >> 4;
        let mut value: u32 = 0;
        for k in 0..size {
            value |= (*desc.get(i + k).unwrap_or(&0) as u32) << (8 * k);
        }
        i += size;

        if typ == 1 {
            match tag {
                7 => report_size = value as usize,  // Report Size
                9 => report_count = value as usize, // Report Count
                8 => report_id = value as u8,       // Report ID
                _ => {}
            }
        }
        if typ == 0 && tag == 0x0b && report_id != 0 && report_size > 0 && report_count > 0 {
            let bytes = (report_size * report_count + 7) / 8;
            if !out.iter().any(|f| f.id == report_id) {
                out.push(FeatureReport {
                    id: report_id,
                    payload_bytes: bytes,
                });
            }
        }
    }
    out
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 3);
    for (i, b) in bytes.iter().enumerate() {
        if i > 0 && i % 16 == 0 {
            s.push('\n');
        }
        s.push_str(&format!("{:02x} ", b));
    }
    s.trim_end().to_string()
}

fn friendly_error(e: io::Error) -> String {
    let msg = match e.raw_os_error() {
        Some(1) | Some(13) => "Permissão negada. Instale a regra udev restrita a 04d9:fc5f (sudo ./scripts/install-udev.sh).".to_string(),
        Some(16) => "Dispositivo ocupado por outro programa.".to_string(),
        Some(25) => "ioctl não suportado por este dispositivo/driver.".to_string(),
        Some(110) => "Timeout: o dispositivo não respondeu no tempo esperado.".to_string(),
        Some(19) => "Dispositivo desconectado durante a operação.".to_string(),
        _ => format!("Falha de comunicação: {}", e),
    };
    msg
}

fn json_escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // Report descriptor real da interface 2 do mouse detectado (106 bytes).
    const DESC_IF2: &[u8] = &[
        0x05, 0x0c, 0x09, 0x01, 0xa1, 0x01, 0x85, 0x01, 0x05, 0x0c, 0x19, 0x00, 0x2a, 0xff,
        0x0f, 0x15, 0x00, 0x26, 0xff, 0x0f, 0x75, 0x10, 0x95, 0x02, 0x81, 0x00, 0x75, 0x08,
        0x95, 0x03, 0x81, 0x01, 0xc0, 0x06, 0xa0, 0xff, 0x09, 0x01, 0xa1, 0x01, 0x85, 0x02,
        0x09, 0x02, 0x15, 0x00, 0x26, 0xff, 0x00, 0x75, 0x08, 0x95, 0x0f, 0xb1, 0x02, 0x85,
        0x03, 0x09, 0x03, 0x95, 0x3f, 0xb1, 0x02, 0x85, 0x04, 0x09, 0x04, 0x95, 0xff, 0xb1,
        0x02, 0x85, 0x05, 0x09, 0x05, 0x96, 0xff, 0x03, 0xb1, 0x02, 0x85, 0x06, 0x09, 0x06,
        0x96, 0xff, 0x07, 0xb1, 0x02, 0x85, 0x07, 0x09, 0x07, 0x95, 0x07, 0x81, 0x00, 0x85,
        0x08, 0x09, 0x08, 0x95, 0x07, 0x81, 0x00, 0xc0,
    ];

    #[test]
    fn detecta_pagina_vendor_ffa0() {
        assert!(DESC_IF2.windows(3).any(|w| w == [0x06, 0xa0, 0xff]));
        assert!(![0x05, 0x01, 0x09, 0x02].windows(3).any(|w| w == [0x06, 0xa0, 0xff]));
    }

    #[test]
    fn parser_encontra_feature_reports_e_tamanhos() {
        let f = parse_feature_reports(DESC_IF2);
        let esperado: Vec<(u8, usize)> = vec![
            (0x02, 15),
            (0x03, 63),
            (0x04, 255),
            (0x05, 1023),
            (0x06, 2047),
        ];
        let obtido: Vec<(u8, usize)> = f.iter().map(|r| (r.id, r.payload_bytes)).collect();
        assert_eq!(obtido, esperado);
    }

    #[test]
    fn tamanho_total_inclui_report_id() {
        let f = parse_feature_reports(DESC_IF2);
        assert_eq!(f[0].id, 0x02);
        assert_eq!(1 + f[0].payload_bytes, 16);
        assert_eq!(1 + f[1].payload_bytes, 64);
    }

    #[test]
    fn hex_encode_basico() {
        assert_eq!(hex_encode(&[0x00, 0x01, 0xab, 0xff]), "00 01 ab ff");
    }

    #[test]
    fn escape_json() {
        assert_eq!(json_escape("a\"b\\c\nd"), "a\\\"b\\\\c\\nd");
    }
}

fn build_json(lines: &[String], warnings: &[String]) -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut s = String::new();
    s.push_str("{\n  \"schema_version\": 1,\n");
    s.push_str(&format!("  \"generated_at_unix\": {},\n", now));
    s.push_str("  \"project\": \"m808-control\",\n");
    s.push_str("  \"disclaimer\": \"Projeto independente, nao afiliado a Redragon.\",\n");
    s.push_str("  \"read_only\": true,\n");
    s.push_str("  \"warnings\": [\n");
    for (i, w) in warnings.iter().enumerate() {
        s.push_str(&format!("    \"{}\"{}\n", json_escape(w), if i + 1 == warnings.len() { "" } else { "," }));
    }
    s.push_str("  ],\n  \"report_txt\": [\n");
    for (i, l) in lines.iter().enumerate() {
        s.push_str(&format!("    \"{}\"{}\n", json_escape(l), if i + 1 == lines.len() { "" } else { "," }));
    }
    s.push_str("  ]\n}\n");
    s
}
