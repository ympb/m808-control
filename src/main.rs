//! Binário de entrada: GUI, capacidades e despejos somente leitura do mouse.

use m808_control::device::DeviceManager;
use m808_control::transport::HidrawTransport;
use m808_control::{capabilities, detection, PROJECT_NAME, VERSION};

fn open() -> Result<DeviceManager<HidrawTransport>, String> {
    let devices = detection::scan().map_err(|e| e.to_string())?;
    let iface = detection::config_interface(&devices)
        .ok_or_else(|| "interface 0xffa0 não encontrada".to_string())?;
    let t = HidrawTransport::open(&format!("/dev/{}", iface.hidraw)).map_err(|e| e.to_string())?;
    Ok(DeviceManager::new(t))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--version") | Some("-V") => println!("{} {}", PROJECT_NAME, VERSION),
        Some("--gui") => m808_control::gui::run(),
        Some("--capabilities") => {
            for c in capabilities::CAPABILITIES {
                println!("{:<38} {:?} — {}", c.name, c.evidence, c.note);
            }
        }
        Some("--dump-config") => match open().and_then(|mut d| d.read_config().map_err(|e| e.to_string())) {
            Ok(cfg) => {
                println!("perfil ativo: {}", cfg.active_profile + 1);
                for p in &cfg.profiles {
                    println!("perfil {}: polling byte 0x{:02x}, estágio ativo {}", p.index + 1, p.polling, p.active_stage + 1);
                    for (i, b) in p.buttons.iter().enumerate() {
                        let nome = m808_control::buttons::index_of(*b)
                            .map(|i| m808_control::buttons::ACTIONS[i].name)
                            .unwrap_or("código desconhecido");
                        println!("  botão {:>2}: {:02x} {:02x} {:02x} {:02x}  {}", i + 1, b[0], b[1], b[2], b[3], nome);
                        if let Some((slot, mode, loops)) = m808_control::macros::parse_binding(*b) {
                            println!("           -> macro {}, modo {:?}, loops {}", slot + 1, mode, loops);
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("erro: {}", e);
                std::process::exit(1);
            }
        },
        Some("--dump-macros") => match open().and_then(|mut d| d.read_macros().map_err(|e| e.to_string())) {
            Ok(slots) => {
                for (i, slot) in slots.iter().enumerate() {
                    let evs = m808_control::macros::decode(slot);
                    if evs.is_empty() {
                        println!("macro {:>2}: vazia", i + 1);
                    } else {
                        let linhas: Vec<String> = evs
                            .iter()
                            .map(|e| m808_control::macros::event_label(*e))
                            .collect();
                        println!("macro {:>2}: {}", i + 1, linhas.join(" | "));
                    }
                }
            }
            Err(e) => {
                eprintln!("erro: {}", e);
                std::process::exit(1);
            }
        },
        Some("--help") | Some("-h") | None => {
            println!("{} {}", PROJECT_NAME, VERSION);
            println!("Use --gui para abrir a interface.");
            println!("Leitura: --capabilities, --dump-config, --dump-macros");
            println!("Projeto independente, não afiliado à Redragon.");
        }
        Some(other) => {
            eprintln!("Opção desconhecida: {}", other);
            std::process::exit(1);
        }
    }
}
