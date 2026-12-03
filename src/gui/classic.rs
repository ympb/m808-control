//! Interface “clássica”: layout fixo inspirado no software original.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use gtk4 as gtk;
use gtk::gio::prelude::ApplicationExtManual;
use gtk::prelude::*;
use gtk::{Application, Box, Button, ContentFit, Fixed, Label, Picture, Popover, Scale, Stack, ToggleButton};


use crate::device::DeviceManager;
use crate::state::DeviceConfig;
use crate::transport::HidrawTransport;
use crate::{buttons, detection, macros};

const W: i32 = 804;
const H: i32 = 650;

#[derive(Clone)]
struct Classic {
    config: Rc<RefCell<Option<DeviceConfig>>>,
    local: Rc<RefCell<Option<DeviceConfig>>>,
    status: Label,
    dpi: Label,
    polling: Label,
    rgb: Label,
    acoes: Rc<RefCell<Vec<Button>>>,
    radios: Rc<RefCell<Vec<gtk::CheckButton>>>,
}

fn asset(nome: &str) -> String {
    let instalado = format!("/usr/share/m808-control/assets/{}", nome);
    if Path::new(&instalado).exists() {
        instalado
    } else {
        format!("assets/{}", nome)
    }
}

fn lbl(txt: &str, cls: &str) -> Label {
    let l = Label::new(Some(txt));
    if !cls.is_empty() {
        l.add_css_class(cls);
    }
    l
}

pub fn run() {
    let app = Application::builder()
        .application_id("com.m808control.M808ControlClassic")
        .build();
    app.connect_activate(build);
    app.run_with_args(&["m808-control"] as &[&str]);
}

fn build(app: &Application) {
    let provider = gtk::CssProvider::new();
    provider.load_from_string(include_str!("classic.css"));
    if let Some(display) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("REDRAGON Gaming Mouse")
        .default_width(W)
        .default_height(H)
        .resizable(false)
        .build();
    window.set_size_request(W, H);

    let root = Fixed::new();
    root.set_size_request(W, H);

    let logo = Picture::for_filename(asset("redragon-logo.png"));
    logo.set_content_fit(ContentFit::Fill);
    logo.set_width_request(150);
    logo.set_height_request(89);
    root.put(&logo, 55.0, 58.0);
    let emblema = Picture::for_filename(asset("redragon-logo.png"));
    emblema.set_content_fit(ContentFit::Fill);
    emblema.set_width_request(60);
    emblema.set_height_request(60);
    root.put(&emblema, 365.0, 30.0);
    let rgb = lbl("RGB", "classic-rgb");
    root.put(&rgb, 646.0, 55.0);
    let gaming = lbl("GAMING MOUSE", "classic-gaming");
    root.put(&gaming, 646.0, 105.0);

    let painel = gtk::Frame::new(None);
    painel.add_css_class("classic-panel");
    painel.set_width_request(680);
    painel.set_height_request(426);
    root.put(&painel, 62.0, 148.0);

    let stack = Stack::new();
    stack.set_width_request(662);
    stack.set_height_request(360);

    let (geral, stato) = build_geral();
    stack.add_named(&geral, Some("general"));
    let (dpi_page, dpi_lbl) = build_dpi();
    stack.add_named(&dpi_page, Some("dpi"));
    let (light_page, light_lbl) = build_light();
    stack.add_named(&light_page, Some("light"));
    let info = build_info();
    stack.add_named(&info, Some("info"));
    let (botoes, _) = super::build_buttons_page();
    stack.add_named(&botoes, Some("buttons"));
    let (macros, _) = super::build_macros_page();
    stack.add_named(&macros, Some("macros"));
    let (perfis, _) = super::build_profiles_page();
    stack.add_named(&perfis, Some("profiles"));

    // Quatro abas, exatamente como no software original.
    let abas = [
        ("general", "General"),
        ("dpi", "DPI"),
        ("light", "Light"),
        ("info", "Info"),
    ];
    let mut x = 72.0;
    for (id, titulo) in abas {
        let aba = ToggleButton::new();
        aba.set_label(titulo);
        aba.set_width_request(160);
        aba.set_height_request(28);
        aba.add_css_class("classic-tab");
        if id == "general" {
            aba.set_active(true);
            aba.add_css_class("classic-active");
        }
        let aba_clone = aba.clone();
        aba.connect_toggled(move |b| {
            if b.is_active() {
                b.add_css_class("classic-active");
            } else {
                b.remove_css_class("classic-active");
            }
            let _ = &aba_clone;
        });
        root.put(&aba, x, 168.0);
        let s = stack.clone();
        let id = id.to_string();
        aba.connect_clicked(move |b| {
            if b.is_active() {
                s.set_visible_child_name(&id);
            }
        });
        x += 169.0;
    }
    root.put(&stack, 72.0, 205.0);

    // Perfis e ações (barra inferior estilo original).
    let mut px = 110.0;
    for i in 0..5 {
        let p = ToggleButton::new();
        p.set_label(&format!("Profile {}", i + 1));
        p.set_width_request(80);
        p.set_height_request(26);
        p.add_css_class("classic-profile");
        if i == 0 {
            p.set_active(true);
            p.add_css_class("classic-active");
        }
        let p_clone = p.clone();
        p.connect_toggled(move |b| {
            if b.is_active() {
                b.add_css_class("classic-active");
            } else {
                b.remove_css_class("classic-active");
            }
            let _ = &p_clone;
        });
        let st = stato.clone();
        p.connect_clicked(move |_| ativar_perfil(&st, i as u8));
        root.put(&p, px, 545.0);
        px += 84.0;
    }
    let mut ax = 60.0;
    for titulo in ["Save as", "Load", "Restore", "OK", "Cancel", "Apply"] {
        let b = Button::with_label(titulo);
        b.set_width_request(88);
        b.set_height_request(28);
        b.add_css_class("classic-action");
        ax += match titulo {
            "Save as" | "Load" => 92.0,
            _ => 96.0,
        };
        root.put(&b, ax - 88.0, 590.0);
    }
    // Atalhos para os editores funcionais, sem quebrar as 4 abas do original.
    for (titulo, pagina) in [("Buttons", "buttons"), ("Macro", "macros"), ("Profile", "profiles")] {
        let b = Button::with_label(titulo);
        b.set_width_request(74);
        b.set_height_request(28);
        b.add_css_class("classic-action");
        let s = stack.clone();
        let p = pagina.to_string();
        b.connect_clicked(move |_| s.set_visible_child_name(&p));
        root.put(&b, ax, 590.0);
        ax += 78.0;
    }

    window.set_child(Some(&root));
    window.present();

    // Leitura automática ao abrir.
    let _ = &dpi_lbl;
    atualizar(&stato, &stato.dpi.clone(), &light_lbl);
}

fn build_geral() -> (Box, Classic) {
    let page = Fixed::new();
    page.set_width_request(662);
    page.set_height_request(360);

    let mouse = Picture::for_filename(asset("mouse-classic.svg"));
    mouse.set_content_fit(ContentFit::Fill);
    mouse.set_width_request(140);
    mouse.set_height_request(240);
    page.put(&mouse, 38.0, 18.0);

    let acoes: Rc<RefCell<Vec<Button>>> = Rc::new(RefCell::new(Vec::new()));
    for i in 0..11 {
        let num = lbl(&format!("{}", i + 1), "classic-num");
        num.set_width_request(24);
        page.put(&num, 222.0, (10 + i * 30) as f64);
        let btn = Button::with_label("key");
        btn.set_width_request(140);
        btn.set_height_request(26);
        btn.add_css_class("classic-redbtn");
        let a = acoes.clone();
        btn.connect_clicked(move |b| mostrar_acoes(b, i, &a));
        page.put(&btn, 252.0, (10 + i * 30) as f64);
        acoes.borrow_mut().push(btn.clone());
    }

    // Painel direito igual ao original: barras + polling.
    let mut sy = 8.0;
    for nome in ["Acceleration", "Pointer speed", "Scroll speed", "Double-click"] {
        let l = lbl(nome, "classic-section");
        page.put(&l, 438.0, sy);
        let scale = Scale::with_range(gtk::Orientation::Horizontal, 0.0, 20.0, 1.0);
        scale.set_width_request(210);
        scale.set_height_request(18);
        scale.set_sensitive(false);
        scale.add_css_class("classic-scale");
        scale.set_value(6.0);
        page.put(&scale, 438.0, sy + 20.0);
        sy += 48.0;
    }
    let poll_lbl = lbl("Polling rate", "classic-section");
    page.put(&poll_lbl, 438.0, sy);
    let radios: Rc<RefCell<Vec<gtk::CheckButton>>> = Rc::new(RefCell::new(Vec::new()));
    let mut rx = 438.0;
    for (_, txt) in [("8", "125HZ"), ("4", "250HZ"), ("2", "500HZ"), ("1", "1000HZ")] {
        let rb = gtk::CheckButton::with_label(txt);
        rb.add_css_class("classic-poll");
        rb.set_sensitive(false);
        page.put(&rb, rx, sy + 22.0);
        radios.borrow_mut().push(rb.clone());
        rx += 52.0;
    }

    let dpi = lbl("DPI: —", "classic-value");
    dpi.set_width_request(210);
    page.put(&dpi, 438.0, sy + 52.0);
    let polling = lbl("Polling: —", "classic-value");
    polling.set_width_request(210);
    page.put(&polling, 438.0, sy + 72.0);
    let rgb = lbl("RGB: —", "classic-value");
    rgb.set_width_request(210);
    page.put(&rgb, 438.0, sy + 92.0);
    let status = lbl("Conectando…", "classic-status");
    status.set_width_request(210);
    page.put(&status, 438.0, sy + 112.0);

    let caixa = Box::builder().orientation(gtk::Orientation::Vertical).build();
    caixa.append(&page);
    (
        caixa,
        Classic {
            config: Rc::new(RefCell::new(None)),
            local: Rc::new(RefCell::new(None)),
            status,
            dpi,
            polling,
            rgb,
            acoes,
            radios,
        },
    )
}

fn build_dpi() -> (Box, Label) {
    let fixed = Fixed::new();
    fixed.set_width_request(662);
    fixed.set_height_request(360);
    let titulo = lbl("DPI stages", "classic-section");
    fixed.put(&titulo, 20.0, 10.0);
    let detalhe = lbl("Estágios lidos automaticamente ao abrir.", "classic-value");
    detalhe.set_width_request(600);
    fixed.put(&detalhe, 20.0, 44.0);
    let caixa = Box::builder().orientation(gtk::Orientation::Vertical).build();
    caixa.append(&fixed);
    (caixa, detalhe)
}

fn build_light() -> (Box, Label) {
    let fixed = Fixed::new();
    fixed.set_width_request(662);
    fixed.set_height_request(360);
    let mut x = 20.0;
    for nome in [
        "Breathing",
        "Neon",
        "Static",
        "Wave",
        "Trail",
        "Reactive",
        "Flash",
        "Off",
    ] {
        let b = ToggleButton::new();
        b.set_label(nome);
        b.set_width_request(76);
        b.add_css_class("classic-effect");
        fixed.put(&b, x, 12.0);
        x += 78.0;
    }
    let swatches = ["#ff0000", "#ff6600", "#ffff00", "#00ff00", "#00ffff", "#0000ff", "#ac00cb"];
    let mut sx = 20.0;
    for cor in swatches {
        let b = Button::new();
        b.set_width_request(28);
        b.set_height_request(28);
        b.add_css_class("classic-swatch");
        b.set_tooltip_text(Some(cor));
        let mut provider = gtk::CssProvider::new();
        let css = format!("button {{ background-color: {}; border: 1px solid #888; }}", cor);
        provider.load_from_string(&css);
        b.style_context().add_provider(&provider, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
        fixed.put(&b, sx, 60.0);
        sx += 32.0;
    }
    let detalhe = lbl("Efeito/cor lidos do mouse.", "classic-value");
    detalhe.set_width_request(600);
    fixed.put(&detalhe, 20.0, 120.0);
    let caixa = Box::builder().orientation(gtk::Orientation::Vertical).build();
    caixa.append(&fixed);
    (caixa, detalhe)
}

fn build_info() -> Box {
    let fixed = Fixed::new();
    fixed.set_width_request(662);
    fixed.set_height_request(360);
    let linhas = [
        "VID:PID — 04d9:fc5f",
        "Produto USB — USB Gaming Mouse",
        "bcdDevice — 0x0120 (revisão USB, não firmware)",
        "Interfaces — 3 HID; configuração na 0xffa0",
        "Driver — hid-generic; /dev/hidraw0..2",
        "Projeto independente — não afiliado à Redragon",
    ];
    for (i, l) in linhas.iter().enumerate() {
        let w = lbl(l, "classic-value");
        w.set_width_request(620);
        fixed.put(&w, 20.0, (15 + i * 28) as f64);
    }
    let caixa = Box::builder().orientation(gtk::Orientation::Vertical).build();
    caixa.append(&fixed);
    caixa
}

fn mostrar_acoes(btn: &Button, _indice: usize, acoes: &Rc<RefCell<Vec<Button>>>) {
    let popover = Popover::new();
    popover.set_parent(btn);
    let lista = gtk::ListBox::new();
    for acao in buttons::ACTIONS {
        let row = gtk::ListBoxRow::new();
        row.set_child(Some(&lbl(&format!("{} · {}", acao.category.name(), acao.name), "")));
        lista.append(&row);
    }
    let b = btn.clone();
    let _ = &acoes;
    lista.connect_row_selected(move |_, row| {
        if let Some(r) = row {
            let i = r.index();
            if i >= 0 {
                if let Some(a) = buttons::ACTIONS.get(i as usize) {
                    b.set_label(a.name);
                }
            }
        }
    });
    popover.set_child(Some(&lista));
    popover.popup();
}

fn open() -> Result<DeviceManager<HidrawTransport>, String> {
    let devices = detection::scan().map_err(|e| e.to_string())?;
    let iface = detection::config_interface(&devices)
        .ok_or_else(|| "interface 0xffa0 não encontrada".to_string())?;
    let t = HidrawTransport::open(&format!("/dev/{}", iface.hidraw)).map_err(|e| e.to_string())?;
    Ok(DeviceManager::new(t))
}

fn atualizar(stato: &Classic, dpi: &Label, light: &Label) {
    let mut d = match open() {
        Ok(d) => d,
        Err(e) => {
            stato.status.set_label(&e.to_string());
            return;
        }
    };
    match d.read_config() {
        Ok(cfg) => {
            let p = &cfg.profiles[0];
            let ativo = p.stages.get(p.active_stage as usize).and_then(|s| s.cpi);
            dpi.set_label(&format!(
                "DPI ativo: {}",
                ativo.map(|v| v.to_string()).unwrap_or_else(|| "?".into())
            ));
            let hz = crate::validation::Polling::from_byte(p.polling)
                .map(|v| v.as_hz().to_string())
                .unwrap_or_else(|| format!("0x{:02x}", p.polling));
            stato.polling.set_label(&format!("Polling gravado: {} Hz", hz));
            let bytes = [8u8, 4, 2, 1];
            for (rb, b) in stato.radios.borrow().iter().zip(bytes.iter()) {
                rb.set_active(*b == p.polling);
            }
            stato.rgb.set_label(&format!(
                "RGB: #{:02X}{:02X}{:02X} · brilho {}",
                p.lighting.r, p.lighting.g, p.lighting.b, p.lighting.brightness
            ));
            for (i, b) in p.buttons.iter().enumerate() {
                if let Some(btn) = stato.acoes.borrow().get(i) {
                    let nome = if let Some((slot, _, _)) = macros::parse_binding(*b) {
                        format!("Macro {}", slot + 1)
                    } else {
                        buttons::index_of(*b)
                            .map(|j| buttons::ACTIONS[j].name.to_string())
                            .unwrap_or_else(|| "key".to_string())
                    };
                    btn.set_label(&nome);
                }
            }
            light.set_label(&format!(
                "Efeito 0x{:02x}/0x{:02x} · cor #{:02X}{:02X}{:02X}",
                p.lighting.mode, p.lighting.variant, p.lighting.r, p.lighting.g, p.lighting.b
            ));
            *stato.config.borrow_mut() = Some(cfg.clone());
            *stato.local.borrow_mut() = Some(cfg);
            stato.status.set_label("Conectado — leitura realizada agora");
        }
        Err(e) => stato.status.set_label(&e.to_string()),
    }
}

fn ativar_perfil(stato: &Classic, idx: u8) {
    let mut d = match open() {
        Ok(d) => d,
        Err(e) => {
            stato.status.set_label(&e.to_string());
            return;
        }
    };
    match crate::apply::apply_active_profile(&mut d.transport, idx, 8) {
        Ok(r) => {
            stato.status.set_label(&r.message);
            if let Some(cfg) = r.verified {
                *stato.config.borrow_mut() = Some(cfg.clone());
                *stato.local.borrow_mut() = Some(cfg);
            }
        }
        Err(e) => stato.status.set_label(&e.to_string()),
    }
}
