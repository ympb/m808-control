//! GUI GTK4 — primeira fatia. Acesso ao hardware somente ao clicar em "Conectar".
//! Escrita permanece desabilitada: nenhum `f3`/`f1` é enviado pela GUI.
//!
//! `ComboBoxText` está marcado como deprecado no GTK 4.10, mas continua
//! disponível e é usado aqui para manter a primeira fatia simples.

#![allow(deprecated)]

pub(crate) mod classic;
mod theme;

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use gtk4 as gtk;
use gtk::gio::prelude::ApplicationExtManual;
use gtk::prelude::*;
use gtk::{
    Align, Application, ApplicationWindow, Box, Button, ButtonsType, CheckButton, ColorDialogButton,
    ComboBoxText, Entry, Frame, Image, Label, ListBox, MessageDialog, MessageType,
    Orientation, ResponseType, ScrolledWindow, SpinButton, Stack, ToggleButton,
};

use crate::apply::{apply_active_profile, apply_macros, apply_plan, ApplyPlan};
use crate::detection;
use crate::error::M808Error;
use crate::device::DeviceManager;
use crate::persistence;
use crate::queue::OutcomeStatus;
use crate::state::DeviceConfig;
use crate::transport::{usb_reset, HidrawTransport};
use crate::validation::Polling;

#[derive(Clone)]
struct Dashboard {
    status: Label,
    profile: Label,
    dpi: Label,
    polling: Label,
    rgb: Label,
    summary: Label,
    pending: Label,
    preview: Label,
}

#[derive(Clone)]
struct DpiView {
    stages: Label,
    combos: Vec<ComboBoxText>,
    toggles: Vec<CheckButton>,
    polling: ComboBoxText,
}

#[derive(Clone)]
struct ProfilesView {
    list: ListBox,
    detail: Label,
    activate: Button,
    name: Entry,
    save: Button,
    load: Button,
}

#[derive(Clone)]
struct MacrosView {
    slots: ListBox,
    events: ListBox,
    add_kind: ComboBoxText,
    code: SpinButton,
    add: Button,
    new_macro: Button,
    stop: Button,
    remove: Button,
    up: Button,
    down: Button,
    duplicate: Button,
    insert_delay: Button,
    copy: Button,
    cut: Button,
    paste: Button,
    edit_sel: Button,
    clear: Button,
    apply: Button,
    name: Entry,
    mode: ComboBoxText,
    loops: SpinButton,
    default_delay: SpinButton,
    record_delay: CheckButton,
    use_default_delay: CheckButton,
    library_name: Entry,
    save: Button,
    load: Button,
    record: ToggleButton,
}

#[derive(Clone)]
struct ButtonsView {
    combos: Vec<ComboBoxText>,
    current: Vec<Label>,
    macro_slot: ComboBoxText,
    macro_mode: ComboBoxText,
    macro_loops: SpinButton,
}

#[derive(Clone)]
struct LightingView {
    detail: Label,
    r: SpinButton,
    g: SpinButton,
    b: SpinButton,
    brightness: SpinButton,
    effect: ComboBoxText,
    speed: ComboBoxText,
    color: ColorDialogButton,
}

#[derive(Clone)]
struct UiState {
    /// Última leitura real do mouse.
    config: Rc<RefCell<Option<DeviceConfig>>>,
    /// Cópia editada localmente (ainda não aplicada).
    local: Rc<RefCell<Option<DeviceConfig>>>,
    header_status: Label,
    pending: Label,
    preview: Label,
    apply: Button,
    window: ApplicationWindow,
    dashboard: Dashboard,
    dpi: DpiView,
    buttons: ButtonsView,
    macros: MacrosView,
    profiles: ProfilesView,
    profiles_data: Rc<RefCell<Option<Vec<crate::state::ProfileConfig>>>>,
    macro_slots: Rc<RefCell<Option<Vec<[u8; crate::macros::SLOT_LEN]>>>>,
    local_macros: Rc<RefCell<Option<Vec<[u8; crate::macros::SLOT_LEN]>>>>,
    selected_macro: Rc<RefCell<usize>>,
    selected_event: Rc<RefCell<Option<usize>>>,
    macro_meta: Rc<RefCell<Option<Vec<crate::macros::MacroMeta>>>>,
    macro_clipboard: Rc<RefCell<Option<crate::macros::Event>>>,
    recording: Rc<RefCell<bool>>,
    last_key_time: Rc<RefCell<Option<std::time::Instant>>>,
    selected_profile: Rc<RefCell<usize>>,
    lighting: LightingView,
}

pub fn run() {
    // Interface clássica é o padrão (pedido do usuário). M808_MODERN=1
    // mantém a versão anterior disponível.
    if std::env::var("M808_MODERN").is_err() {
        classic::run();
        return;
    }
    let app = Application::builder()
        .application_id("com.m808control.M808Control")
        .build();
    app.connect_activate(build_ui);
    // argv limpo: o parser do GTK não deve ver as opções do nosso CLI.
    app.run_with_args(&["m808-control"] as &[&str]);
}

pub(crate) fn text(text: &str, class: &str) -> Label {
    let l = Label::builder().label(text).halign(Align::Start).build();
    l.set_xalign(0.0);
    l.set_wrap(true);
    if !class.is_empty() {
        l.add_css_class(class);
    }
    l
}

fn card(title: &str, subtitle: Option<&str>) -> (Frame, Box) {
    let frame = Frame::new(None);
    frame.add_css_class("m808-card");
    let inner = Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(10)
        .build();
    inner.append(&text(title, "m808-title"));
    if let Some(s) = subtitle {
        inner.append(&text(s, "m808-subtitle"));
    }
    frame.set_child(Some(&inner));
    (frame, inner)
}

fn badge(label: &str, class: &str) -> Label {
    let l = Label::new(Some(label));
    l.add_css_class("m808-badge");
    if !class.is_empty() {
        l.add_css_class(class);
    }
    l
}

fn build_ui(app: &Application) {
    let provider = gtk::CssProvider::new();
    provider.load_from_string(theme::CSS);
    if let Some(display) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let window = ApplicationWindow::builder()
        .application(app)
        .title("REDRAGON Gaming Mouse")
        .default_width(880)
        .default_height(700)
        .build();
    window.add_css_class("m808-window");

    let root = Box::builder().orientation(Orientation::Vertical).build();
    root.set_size_request(860, 660);
    root.set_hexpand(true);
    root.set_vexpand(true);

    // Cabeçalho no estilo do software original: logo à esquerda, emblema ao
    // centro e "RGB GAMING MOUSE" à direita.
    let topo = Box::builder().orientation(Orientation::Horizontal).spacing(10).build();
    topo.add_css_class("m808-topbar");
    let caminho_logo = if Path::new("/usr/share/m808-control/assets/redragon-logo.png").exists() {
        "/usr/share/m808-control/assets/redragon-logo.png"
    } else {
        "assets/redragon-logo.png"
    };
    let logo = Image::from_file(caminho_logo);
    logo.set_width_request(150);
    topo.append(&logo);

    let emblema = Box::builder().orientation(Orientation::Vertical).build();
    emblema.add_css_class("m808-emblem");
    let emblema_img = Image::from_file(caminho_logo);
    emblema_img.set_width_request(58);
    emblema.append(&emblema_img);
    topo.append(&emblema);

    let marca = Box::builder().orientation(Orientation::Vertical).build();
    marca.set_hexpand(true);
    let rgb = text("RGB", "m808-rgb-title");
    rgb.set_halign(gtk::Align::End);
    marca.append(&rgb);
    let gaming = text("GAMING MOUSE", "m808-gaming");
    gaming.set_halign(gtk::Align::End);
    marca.append(&gaming);
    topo.append(&marca);
    root.append(&topo);

    let stack = Stack::new();
    stack.set_hexpand(true);
    stack.set_vexpand(true);
    let (dashboard_page, dashboard) = build_dashboard();
    let (dpi_page, dpi) = build_dpi_page();
    let (buttons_page, buttons) = build_buttons_page();
    let (macros_page, macros) = build_macros_page();
    let (profiles_page, profiles) = build_profiles_page();
    let (light_page, lighting) = build_lighting_page();

    let info_page = Box::builder().orientation(Orientation::Vertical).spacing(10).build();
    info_page.append(&build_device_page());
    info_page.append(&placeholder(
        "Diagnostics",
        "Relatório completo: tools/m808-control-diag",
    ));
    info_page.append(&build_settings_page());

    let pages: Vec<(&str, &str, gtk::Widget)> = vec![
        ("general", "General", dashboard_page.upcast()),
        ("dpi", "DPI", dpi_page.upcast()),
        ("light", "Light", light_page.upcast()),
        ("buttons", "Buttons", buttons_page.upcast()),
        ("macros", "Macro", macros_page.upcast()),
        ("profiles", "Profile", profiles_page.upcast()),
        ("info", "Info", info_page.upcast()),
    ];

    // Barra de abas horizontal, no lugar da sidebar.
    let abas = Box::builder().orientation(Orientation::Horizontal).spacing(3).build();
    abas.add_css_class("m808-tabs");
    for (name, title, _) in &pages {
        let aba = gtk::ToggleButton::new();
        aba.set_label(title);
        aba.set_widget_name(name);
        aba.add_css_class("m808-tab");
        abas.append(&aba);
        let s = stack.clone();
        let n = name.to_string();
        aba.connect_clicked(move |btn| {
            if btn.is_active() {
                s.set_visible_child_name(&n);
            }
        });
    }
    root.append(&abas);

    for (name, _, widget) in &pages {
        stack.add_named(widget, Some(name));
    }
    let pagina_inicial = std::env::var("M808_PAGE").unwrap_or_else(|_| "general".to_string());
    let stack_idle = stack.clone();
    let pagina_idle = pagina_inicial.clone();
    gtk::glib::idle_add_local_once(move || {
        stack_idle.set_visible_child_name(&pagina_idle);
    });

    let scroll = ScrolledWindow::new();
    scroll.set_child(Some(&stack));
    scroll.set_vexpand(true);
    scroll.set_hexpand(true);
    scroll.set_min_content_width(840);
    scroll.set_min_content_height(480);
    root.append(&scroll);

    // Barra inferior no estilo do original: perfis + ações.
    let rodape = Box::builder().orientation(Orientation::Horizontal).spacing(6).build();
    rodape.add_css_class("m808-bottom");
    let mut perfis_botoes: Vec<gtk::ToggleButton> = Vec::new();
    for i in 0..5 {
        let b = gtk::ToggleButton::new();
        b.set_label(&format!("Profile {}", i + 1));
        b.add_css_class("m808-profile");
        if i == 0 {
            b.set_active(true);
        }
        rodape.append(&b);
        perfis_botoes.push(b);
    }
    let header_status = text("0 alterações pendentes", "m808-subtitle");
    header_status.set_hexpand(true);
    rodape.append(&header_status);

    let save_as = Button::with_label("Save as");
    let load_btn = Button::with_label("Load");
    let restore = Button::with_label("Restore");
    let cancel = Button::with_label("Cancel");
    let apply = Button::with_label("Apply");
    apply.add_css_class("m808-primary");
    apply.set_sensitive(false);
    apply.set_tooltip_text(Some("Aplica com confirmação, backup e verificação por releitura."));
    for b in [&save_as, &load_btn, &restore, &cancel, &apply] {
        rodape.append(b);
    }
    root.append(&rodape);

    let state = UiState {
        config: Rc::new(RefCell::new(None)),
        local: Rc::new(RefCell::new(None)),
        header_status: header_status.clone(),
        pending: dashboard.pending.clone(),
        preview: dashboard.preview.clone(),
        apply: apply.clone(),
        window: window.clone(),
        dashboard: dashboard.clone(),
        dpi: dpi.clone(),
        buttons: buttons.clone(),
        macros: macros.clone(),
        profiles: profiles.clone(),
        profiles_data: Rc::new(RefCell::new(None)),
        macro_slots: Rc::new(RefCell::new(None)),
        local_macros: Rc::new(RefCell::new(None)),
        selected_macro: Rc::new(RefCell::new(0)),
        selected_event: Rc::new(RefCell::new(None)),
        macro_meta: Rc::new(RefCell::new(None)),
        macro_clipboard: Rc::new(RefCell::new(None)),
        recording: Rc::new(RefCell::new(false)),
        last_key_time: Rc::new(RefCell::new(None)),
        selected_profile: Rc::new(RefCell::new(0)),
        lighting: lighting.clone(),
    };

    wire_editing(&state);

    // Botões da barra inferior.
    let s = state.clone();
    save_as.connect_clicked(move |_| {
        let nome = s.profiles.name.text().to_string();
        let Some(cfg) = s.local.borrow().clone() else {
            return;
        };
        match persistence::save_profile(&nome, &cfg) {
            Ok(p) => s.dashboard.status.set_label(&format!("Perfil salvo: {}", p.display())),
            Err(e) => s.dashboard.status.set_label(&e.to_string()),
        }
    });
    let s = state.clone();
    load_btn.connect_clicked(move |_| {
        let nome = s.profiles.name.text().to_string();
        match persistence::load_profile(&nome) {
            Ok(cfg) => {
                update_views(&s, &cfg);
                populate_controls(&s, &cfg);
                *s.config.borrow_mut() = Some(cfg.clone());
                *s.local.borrow_mut() = Some(cfg);
                refresh_pending(&s);
                s.dashboard.status.set_label("Perfil local carregado (não enviado).");
            }
            Err(e) => s.dashboard.status.set_label(&e.to_string()),
        }
    });
    let restaurar = |s: &UiState| {
        let Some(cfg) = s.config.borrow().clone() else {
            return;
        };
        *s.local.borrow_mut() = Some(cfg.clone());
        update_views(&s, &cfg);
        populate_controls(&s, &cfg);
        refresh_pending(&s);
        s.dashboard.status.set_label("Alterações descartadas; estado local = estado lido.");
    };
    let s1 = state.clone();
    restore.connect_clicked(move |_| restaurar(&s1));
    let s2 = state.clone();
    cancel.connect_clicked(move |_| {
        let cfg = s2.config.borrow().clone();
        if let Some(cfg) = cfg {
            *s2.local.borrow_mut() = Some(cfg.clone());
            update_views(&s2, &cfg);
            populate_controls(&s2, &cfg);
            refresh_pending(&s2);
            s2.dashboard.status.set_label("Cancelado; nada foi enviado.");
        }
    });

    for (i, botao) in perfis_botoes.into_iter().enumerate() {
        let s = state.clone();
        botao.connect_clicked(move |_| {
            let idx = i as u8;
            let dialog = MessageDialog::builder()
                .transient_for(&s.window)
                .modal(true)
                .title("Ativar perfil")
                .message_type(MessageType::Question)
                .buttons(ButtonsType::OkCancel)
                .text(format!("Ativar o perfil {} no mouse?", idx + 1))
                .build();
            let s2 = s.clone();
            dialog.connect_response(move |dlg, resposta| {
                dlg.close();
                if resposta != ResponseType::Ok {
                    return;
                }
                let (mut transport, _node) = match open_vendor() {
                    Ok(v) => v,
                    Err(e) => {
                        s2.dashboard.status.set_label(&e.to_string());
                        return;
                    }
                };
                match apply_active_profile(&mut transport, idx, 8) {
                    Ok(report) => {
                        s2.dashboard.status.set_label(&report.message);
                        if let Some(cfg) = report.verified {
                            update_views(&s2, &cfg);
                            populate_controls(&s2, &cfg);
                            *s2.config.borrow_mut() = Some(cfg.clone());
                            *s2.local.borrow_mut() = Some(cfg);
                            refresh_pending(&s2);
                        }
                    }
                    Err(e) => s2.dashboard.status.set_label(&e.to_string()),
                }
            });
            dialog.show();
        });
    }

    // Gravação de macro: captura de teclado somente com a janela em foco
    // (Wayland não oferece hook global, mesma limitação do Dragonize).
    let controller = gtk::EventControllerKey::new();
    // Fase Capture: recebe a tecla antes de Entry/SpinButton a consumirem.
    controller.set_propagation_phase(gtk::PropagationPhase::Capture);
    let s = state.clone();
    controller.connect_key_pressed(move |_, key, _, _| {
        if *s.recording.borrow() {
            record_key(&s, key, true);
            return gtk::glib::Propagation::Stop;
        }
        gtk::glib::Propagation::Proceed
    });
    let s = state.clone();
    controller.connect_key_released(move |_, key, _, _| {
        record_key(&s, key, false);
    });
    window.add_controller(controller);

    window.set_child(Some(&root));
    // Conexão automática: sem botão "Conectar". A leitura é somente leitura e
    // acontece na abertura; se o mouse não estiver presente, a UI mostra o erro.
    state
        .dashboard
        .status
        .set_label("Conectando ao mouse automaticamente…");
    connect_clicked(&state);
    window.present();
}

/// Abre a interface de configuração do mouse (página 0xffa0).
fn open_vendor() -> Result<(HidrawTransport, String), M808Error> {
    let devices = detection::scan()?;
    let iface = detection::config_interface(&devices)
        .ok_or_else(|| M808Error::FunctionNotSupported("interface 0xffa0 ausente".into()))?;
    let node = format!("/dev/{}", iface.hidraw);
    let transport = HidrawTransport::open(&node)?;
    Ok((transport, node))
}

fn connect_clicked(state: &UiState) {
    state
        .dashboard
        .status
        .set_label("Conectando… (somente leitura)");

    let (transport, _node) = match open_vendor() {
        Ok(v) => v,
        Err(e) => {
            state.dashboard.status.set_label(&e.to_string());
            return;
        }
    };

    let mut manager = DeviceManager::new(transport);
    match manager.read_config() {
        Ok(cfg) => {
            update_views(state, &cfg);
            populate_controls(state, &cfg);
            *state.config.borrow_mut() = Some(cfg.clone());
            *state.local.borrow_mut() = Some(cfg);
            state
                .dashboard
                .status
                .set_label("Conectado — leitura realizada agora");
            refresh_pending(state);
        }
        Err(e) => state.dashboard.status.set_label(&e.to_string()),
    }

    // Os 5 perfis onboard são lidos separadamente.
    match manager.read_profiles() {
        Ok(lista) => {
            *state.profiles_data.borrow_mut() = Some(lista);
            refresh_profiles_view(state);
        }
        Err(e) => state
            .dashboard
            .status
            .set_label(&format!("Configuração lida; falha ao ler perfis: {}", e)),
    }

    // Macros são lidas separadamente (15 slots × 200 bytes).
    match manager.read_macros() {
        Ok(slots) => {
            *state.macro_slots.borrow_mut() = Some(slots.clone());
            *state.local_macros.borrow_mut() = Some(slots);
            if state.macro_meta.borrow().is_none() {
                let metas: Vec<_> = (0..crate::macros::SLOTS)
                    .map(|i| crate::macros::MacroMeta {
                        name: format!("Macro {}", i + 1),
                        ..Default::default()
                    })
                    .collect();
                *state.macro_meta.borrow_mut() = Some(metas);
            }
            refresh_macro_view(state);
            state.macros.apply.set_sensitive(false);
        }
        Err(e) => state
            .dashboard
            .status
            .set_label(&format!("Configuração lida; falha ao ler macros: {}", e)),
    }
}

fn update_views(state: &UiState, cfg: &DeviceConfig) {
    let p = &cfg.profiles[0];
    state
        .dashboard
        .profile
        .set_label(&format!("{}", cfg.active_profile as u32 + 1));
    let active = p.stages.get(p.active_stage as usize);
    let dpi_text = active
        .and_then(|s| s.cpi)
        .map(|c| c.to_string())
        .unwrap_or_else(|| "desconhecido".to_string());
    state.dashboard.dpi.set_label(&dpi_text);

    let hz = Polling::from_byte(p.polling)
        .map(|x| x.as_hz().to_string())
        .unwrap_or_else(|| format!("0x{:02x}", p.polling));
    state
        .dashboard
        .polling
        .set_label(&format!("{} Hz (gravado, não medido)", hz));

    state.dashboard.rgb.set_label(&format!(
        "#{:02X}{:02X}{:02X} · brilho {}",
        p.lighting.r, p.lighting.g, p.lighting.b, p.lighting.brightness
    ));

    let recognized = p
        .buttons
        .iter()
        .filter(|b| crate::validation::is_known_button_code(b[0]))
        .count();
    state.dashboard.summary.set_label(&format!(
        "{} estágios DPI · {} botões reconhecidos · perfil ativo {}",
        p.stages.len(),
        recognized,
        cfg.active_profile as u32 + 1
    ));

    let mut lines = Vec::new();
    for (i, s) in p.stages.iter().enumerate() {
        let cpi = s
            .cpi
            .map(|c| c.to_string())
            .unwrap_or_else(|| "código desconhecido".to_string());
        lines.push(format!(
            "Estágio {} — {} · {} · ativo {}",
            i + 1,
            cpi,
            if s.enabled { "habilitado" } else { "desabilitado" },
            i as u8 == p.active_stage
        ));
    }
    state.dpi.stages.set_label(&lines.join("\n"));

    let efeito = crate::lighting::index_of(p.lighting.mode, p.lighting.variant)
        .map(|i| crate::lighting::EFFECTS[i].name)
        .unwrap_or("desconhecido (bytes não mapeados)");
    state.lighting.detail.set_label(&format!(
        "Cor #{:02X}{:02X}{:02X}\nEfeito: {} (modo 0x{:02x}/variante 0x{:02x})\nVelocidade 0x{:02x}\nBrilho {} (1–3)\n\nNomes/bytes derivados do driver RDCfg; confirme visualmente no mouse.",
        p.lighting.r,
        p.lighting.g,
        p.lighting.b,
        efeito,
        p.lighting.mode,
        p.lighting.variant,
        p.lighting.speed,
        p.lighting.brightness
    ));
}

/// Carrega os controles com os valores lidos e os habilita para edição local.
fn populate_controls(state: &UiState, cfg: &DeviceConfig) {
    let p = &cfg.profiles[0];
    state
        .dpi
        .polling
        .set_active_id(Some(&p.polling.to_string()));
    for (i, combo) in state.dpi.combos.iter().enumerate() {
        let cpi = p.stages.get(i).and_then(|s| s.cpi).unwrap_or(200);
        combo.set_active_id(Some(&cpi.to_string()));
        if let Some(t) = state.dpi.toggles.get(i) {
            t.set_active(p.stages.get(i).map(|s| s.enabled).unwrap_or(false));
        }
        combo.set_sensitive(true);
    }
    for t in &state.dpi.toggles {
        t.set_sensitive(true);
    }
    for (i, combo) in state.buttons.combos.iter().enumerate() {
        let bytes = p.buttons.get(i).copied().unwrap_or([0; 4]);
        if let Some((slot, mode, loops)) = crate::macros::parse_binding(bytes) {
            if let Some(idx) = crate::buttons::macro_action_index(slot) {
                combo.set_active(Some(idx as u32));
            }
            state.buttons.macro_slot.set_active(Some(slot as u32));
            let id = match mode {
                crate::macros::MacroMode::Loop => "loop",
                crate::macros::MacroMode::WhileHeld => "held",
                crate::macros::MacroMode::Toggle => "toggle",
            };
            state.buttons.macro_mode.set_active_id(Some(id));
            if mode == crate::macros::MacroMode::Loop {
                state.buttons.macro_loops.set_value(loops as f64);
            }
        }
        if let Some(idx) = crate::buttons::index_of(bytes) {
            combo.set_active(Some(idx as u32));
        }
        combo.set_sensitive(crate::buttons::slot_is_editable(i, bytes));
    }
    refresh_button_hints(state);

    state.lighting.r.set_value(p.lighting.r as f64);
    state.lighting.g.set_value(p.lighting.g as f64);
    state.lighting.b.set_value(p.lighting.b as f64);
    state.lighting.brightness.set_value(p.lighting.brightness as f64);
    for spin in [
        &state.lighting.r,
        &state.lighting.g,
        &state.lighting.b,
        &state.lighting.brightness,
    ] {
        spin.set_sensitive(true);
    }

    if let Some(i) = crate::lighting::index_of(p.lighting.mode, p.lighting.variant) {
        state.lighting.effect.set_active(Some(i as u32));
    }
    if let Some(i) = crate::lighting::speed_index(p.lighting.speed) {
        state.lighting.speed.set_active(Some(i as u32));
    }
    state.lighting.color.set_rgba(&gtk::gdk::RGBA::new(
        p.lighting.r as f32 / 255.0,
        p.lighting.g as f32 / 255.0,
        p.lighting.b as f32 / 255.0,
        1.0,
    ));
    for widget in [
        state.lighting.effect.clone().upcast::<gtk::Widget>(),
        state.lighting.speed.clone().upcast::<gtk::Widget>(),
        state.lighting.color.clone().upcast::<gtk::Widget>(),
    ] {
        widget.set_sensitive(true);
    }
    state.dpi.polling.set_sensitive(true);
    state.apply.set_sensitive(true);
}

/// Configuração desejada a partir dos controles, usando a leitura real como base.
fn collect_local(state: &UiState) -> Option<DeviceConfig> {
    let real = state.config.borrow().clone()?;
    let mut desired = real.clone();
    let p = desired.profiles.first_mut()?;

    if let Some(id) = state.dpi.polling.active_id() {
        if let Ok(v) = id.parse::<u8>() {
            p.polling = v;
        }
    }
    for (i, combo) in state.dpi.combos.iter().enumerate() {
        if let Some(id) = combo.active_id() {
            if let Ok(cpi) = id.parse::<u32>() {
                if let Some(stage) = p.stages.get_mut(i) {
                    stage.cpi = Some(cpi);
                }
            }
        }
    }
    for (i, toggle) in state.dpi.toggles.iter().enumerate() {
        if let Some(stage) = p.stages.get_mut(i) {
            stage.enabled = toggle.is_active();
        }
    }
    for (i, combo) in state.buttons.combos.iter().enumerate() {
        let Some(stage_button) = p.buttons.get_mut(i) else { continue };
        if !crate::buttons::slot_is_editable(i, *stage_button) {
            continue;
        }
        if let Some(id) = combo.active_id() {
            if let Ok(idx) = id.parse::<usize>() {
                if let Some(action) = crate::buttons::ACTIONS.get(idx) {
                    if action.bytes[0] == 0x91 {
                        let slot = state
                            .buttons
                            .macro_slot
                            .active_id()
                            .and_then(|v| v.parse::<u8>().ok())
                            .unwrap_or(0);
                        let mode = match state.buttons.macro_mode.active_id().as_deref() {
                            Some("held") => crate::macros::MacroMode::WhileHeld,
                            Some("toggle") => crate::macros::MacroMode::Toggle,
                            _ => crate::macros::MacroMode::Loop,
                        };
                        let loops = state.buttons.macro_loops.value() as u32;
                        *stage_button = crate::macros::binding(slot, mode, loops);
                    } else {
                        *stage_button = action.bytes;
                    }
                }
            }
        }
    }

    p.lighting.r = state.lighting.r.value() as u8;
    p.lighting.g = state.lighting.g.value() as u8;
    p.lighting.b = state.lighting.b.value() as u8;
    p.lighting.brightness = state.lighting.brightness.value() as u8;

    if let Some(id) = state.lighting.effect.active_id() {
        if let Ok(i) = id.parse::<usize>() {
            if let Some(e) = crate::lighting::EFFECTS.get(i) {
                p.lighting.mode = e.mode;
                p.lighting.variant = e.variant;
            }
        }
    }
    if let Some(id) = state.lighting.speed.active_id() {
        if let Ok(v) = id.parse::<u8>() {
            p.lighting.speed = v;
        }
    }
    let rgba = state.lighting.color.rgba();
    p.lighting.r = (rgba.red() * 255.0).round() as u8;
    p.lighting.g = (rgba.green() * 255.0).round() as u8;
    p.lighting.b = (rgba.blue() * 255.0).round() as u8;
    Some(desired)
}

/// Mantém a roda de cor e os campos numéricos sincronizados.
fn sync_color_from_spins(state: &UiState) {
    let rgba = gtk::gdk::RGBA::new(
        (state.lighting.r.value() / 255.0) as f32,
        (state.lighting.g.value() / 255.0) as f32,
        (state.lighting.b.value() / 255.0) as f32,
        1.0,
    );
    state.lighting.color.set_rgba(&rgba);
}

fn sync_spins_from_color(state: &UiState) {
    let c = state.lighting.color.rgba();
    state
        .lighting
        .r
        .set_value((f64::from(c.red()) * 255.0).round());
    state
        .lighting
        .g
        .set_value((f64::from(c.green()) * 255.0).round());
    state
        .lighting
        .b
        .set_value((f64::from(c.blue()) * 255.0).round());
}

/// Recalcula o plano (sem envio) e mostra os bytes exatos que seriam enviados.
fn refresh_pending(state: &UiState) {
    let (Some(real), Some(local)) = (state.config.borrow().clone(), state.local.borrow().clone())
    else {
        return;
    };
    match ApplyPlan::from_diff(&real, &local) {
        Ok(plan) => {
            let n = plan.changes.len();
            let label = format!("{} alterações pendentes (prévia)", n);
            state.pending.set_label(&label);
            state.header_status.set_label(&format!("{} alterações pendentes", n));
            // O botão Aplicar acompanha as mudanças pendentes: não precisa
            // reconectar para habilitá-lo de novo.
            state.apply.set_sensitive(n > 0);
            match plan.packets() {
                Ok(packets) if packets.is_empty() => {
                    state.preview.set_label("Nenhuma alteração pendente.");
                }
                Ok(packets) => {
                    let linhas: Vec<String> = packets
                        .iter()
                        .map(|p| {
                            p.iter()
                                .map(|b| format!("{:02x}", b))
                                .collect::<Vec<_>>()
                                .join(" ")
                        })
                        .collect();
                    state.preview.set_label(&format!(
                        "{} pacote(s) exatos que serão enviados após confirmação:\n{}\n\nNada foi enviado ainda.",
                        packets.len(),
                        linhas.join("\n")
                    ));
                }
                Err(e) => state.preview.set_label(&e.to_string()),
            }
        }
        Err(e) => {
            state.pending.set_label("Configuração inválida");
            state.preview.set_label(&e.to_string());
            state.apply.set_sensitive(false);
        }
    }
}

fn wire_editing(state: &UiState) {
    let edit = |s: &UiState| {
        if let Some(local) = collect_local(s) {
            *s.local.borrow_mut() = Some(local);
            refresh_pending(s);
        }
    };

    let s = state.clone();
    state.dpi.polling.connect_changed(move |_| edit(&s));

    for combo in state.dpi.combos.clone() {
        let s = state.clone();
        combo.connect_changed(move |_| edit(&s));
    }
    for toggle in state.dpi.toggles.clone() {
        let s = state.clone();
        toggle.connect_toggled(move |_| edit(&s));
    }
    // R/G/B <-> roda de cor sincronizados nas duas direções.
    for combo in state.buttons.combos.clone() {
        let s = state.clone();
        combo.connect_changed(move |_| {
            refresh_button_hints(&s);
            edit(&s);
        });
    }
    let s = state.clone();
    state.buttons.macro_slot.connect_changed(move |_| edit(&s));
    let s = state.clone();
    state.buttons.macro_mode.connect_changed(move |_| edit(&s));
    let s = state.clone();
    state.buttons.macro_loops.connect_value_changed(move |_| edit(&s));

    // --- Profiles ---
    let s = state.clone();
    state.profiles.list.connect_row_selected(move |_, row| {
        if let Some(r) = row {
            if let Ok(i) = r.widget_name().parse::<usize>() {
                if i < 5 {
                    *s.selected_profile.borrow_mut() = i;
                    s.profiles.activate.set_sensitive(true);
                    refresh_profiles_view(&s);
                }
            }
        }
    });

    let s = state.clone();
    state.profiles.activate.connect_clicked(move |_| {
        let idx = *s.selected_profile.borrow() as u8;
        let dialog = MessageDialog::builder()
            .transient_for(&s.window)
            .modal(true)
            .title("Ativar perfil")
            .message_type(MessageType::Question)
            .buttons(ButtonsType::OkCancel)
            .text(format!(
                "Ativar o perfil {} no mouse? O perfil ativo será reescrito e verificado por releitura.",
                idx + 1
            ))
            .build();
        let s2 = s.clone();
        dialog.connect_response(move |dlg, resposta| {
            dlg.close();
            if resposta != ResponseType::Ok {
                return;
            }
            let (mut transport, _node) = match open_vendor() {
                Ok(v) => v,
                Err(e) => {
                    s2.dashboard.status.set_label(&e.to_string());
                    return;
                }
            };
            s2.dashboard.status.set_label("Ativando perfil…");
            match apply_active_profile(&mut transport, idx, 8) {
                Ok(report) => {
                    s2.dashboard.status.set_label(if report.confirmed {
                        report.message.as_str()
                    } else {
                        "Perfil enviado, mas não confirmado."
                    });
                    if let Some(cfg) = report.verified {
                        update_views(&s2, &cfg);
                        populate_controls(&s2, &cfg);
                        *s2.config.borrow_mut() = Some(cfg.clone());
                        *s2.local.borrow_mut() = Some(cfg);
                        refresh_pending(&s2);
                        refresh_profiles_view(&s2);
                    }
                }
                Err(e) => s2.dashboard.status.set_label(&e.to_string()),
            }
        });
        dialog.show();
    });

    let s = state.clone();
    state.profiles.save.connect_clicked(move |_| {
        let nome = s.profiles.name.text().to_string();
        let copia_lida = { s.profiles_data.borrow().clone() };
        let Some(perfis) = copia_lida else {
            return;
        };
        let cfg = crate::state::DeviceConfig {
            active_profile: s.config.borrow().as_ref().map(|c| c.active_profile).unwrap_or(0),
            profiles: perfis,
        };
        match persistence::save_profile(&nome, &cfg) {
            Ok(p) => s.dashboard.status.set_label(&format!("Perfil salvo: {}", p.display())),
            Err(e) => s.dashboard.status.set_label(&e.to_string()),
        }
    });

    let s = state.clone();
    state.profiles.load.connect_clicked(move |_| {
        let nome = s.profiles.name.text().to_string();
        match persistence::load_profile(&nome) {
            Ok(cfg) => {
                *s.profiles_data.borrow_mut() = Some(cfg.profiles.clone());
                *s.config.borrow_mut() = Some(cfg.clone());
                *s.local.borrow_mut() = Some(cfg.clone());
                update_views(&s, &cfg);
                populate_controls(&s, &cfg);
                refresh_pending(&s);
                refresh_profiles_view(&s);
                s.dashboard.status.set_label("Perfil local carregado (não enviado ao mouse).");
            }
            Err(e) => s.dashboard.status.set_label(&e.to_string()),
        }
    });

    // --- Macros ---
    let s = state.clone();
    state.macros.slots.connect_row_selected(move |_, row| {
        if let Some(r) = row {
            if let Ok(i) = r.widget_name().parse::<usize>() {
                if i < crate::macros::SLOTS {
                    *s.selected_macro.borrow_mut() = i;
                    refresh_macro_view(&s);
                }
            }
        }
    });

    let s = state.clone();
    state.macros.events.connect_row_selected(move |_, row| {
        if let Some(r) = row {
            if let Ok(i) = r.widget_name().parse::<usize>() {
                *s.selected_event.borrow_mut() = Some(i);
            }
        }
    });

    let s = state.clone();
    state.macros.add.connect_clicked(move |_| {
        let idx = *s.selected_macro.borrow();
        let copia_lida = { s.local_macros.borrow().clone() };
        let Some(mut all) = copia_lida else {
            return;
        };
        let mut eventos = crate::macros::decode(&all[idx]);
        let kind = s.macros.add_kind.active_id().unwrap_or_default();
        let value = s.macros.code.value() as u32;
        let ev = match kind.as_str() {
            "mouse_down" => crate::macros::Event::MouseDown(value as u8),
            "mouse_up" => crate::macros::Event::MouseUp(value as u8),
            "key_down" => crate::macros::Event::KeyDown(value as u8),
            "key_up" => crate::macros::Event::KeyUp(value as u8),
            "delay" => crate::macros::Event::Delay(value),
            _ => return,
        };
        eventos.push(ev);
        if let Some(slot) = crate::macros::encode(&eventos) {
            all[idx] = slot;
            *s.local_macros.borrow_mut() = Some(all);
            refresh_macro_view(&s);
        } else {
            s.dashboard.status.set_label("Macro excedeu 200 bytes.");
        }
    });

    let s = state.clone();
    state.macros.remove.connect_clicked(move |_| {
        let idx = *s.selected_macro.borrow();
        let copia_lida = { s.local_macros.borrow().clone() };
        let Some(mut all) = copia_lida else {
            return;
        };
        let mut eventos = crate::macros::decode(&all[idx]);
        let ev = s.selected_event.borrow().to_owned();
        if let Some(i) = ev {
            if i < eventos.len() {
                eventos.remove(i);
                *s.selected_event.borrow_mut() = Some(i.saturating_sub(1));
            }
        } else {
            eventos.pop();
        }
        if let Some(slot) = crate::macros::encode(&eventos) {
            all[idx] = slot;
            *s.local_macros.borrow_mut() = Some(all);
            refresh_macro_view(&s);
        }
    });

    let s = state.clone();
    state.macros.stop.connect_clicked(move |_| {
        s.macros.record.set_active(false);
        *s.recording.borrow_mut() = false;
        *s.last_key_time.borrow_mut() = None;
        s.dashboard.status.set_label("Gravação parada.");
    });
    let s = state.clone();
    state.macros.new_macro.connect_clicked(move |_| {
        let idx = *s.selected_macro.borrow();
        let copia_lida = { s.local_macros.borrow().clone() };
        let Some(mut all) = copia_lida else {
            return;
        };
        all[idx] = [0u8; crate::macros::SLOT_LEN];
        *s.local_macros.borrow_mut() = Some(all);
        *s.selected_event.borrow_mut() = None;
        let copia_metas = { s.macro_meta.borrow().clone() };
        if let Some(mut metas) = copia_metas {
            if let Some(m) = metas.get_mut(idx) {
                *m = crate::macros::MacroMeta {
                    name: format!("Macro {}", idx + 1),
                    ..Default::default()
                };
            }
            *s.macro_meta.borrow_mut() = Some(metas);
        }
        refresh_macro_view(&s);
    });

    let s = state.clone();
    state.macros.record.connect_toggled(move |btn| {
        let ativo = btn.is_active();
        *s.recording.borrow_mut() = ativo;
        *s.last_key_time.borrow_mut() = None;
        if ativo {
            s.macros.events.set_can_focus(true);
            s.macros.events.grab_focus();
            s.dashboard.status.set_label(
                "Gravando: as teclas vão para a macro (não para o campo de texto).",
            );
        }
    });

    // Metadados da macro selecionada
    let edit_meta = |s: &UiState| {
        let idx = *s.selected_macro.borrow();
        let copia_lida = { s.macro_meta.borrow().clone() };
        let Some(mut metas) = copia_lida else {
            return;
        };
        if let Some(m) = metas.get_mut(idx) {
            m.name = s.macros.name.text().to_string();
            m.mode = match s.macros.mode.active_id().as_deref() {
                Some("held") => crate::macros::MacroMode::WhileHeld,
                Some("toggle") => crate::macros::MacroMode::Toggle,
                _ => crate::macros::MacroMode::Loop,
            };
            m.loops = s.macros.loops.value() as u32;
            m.default_delay = s.macros.default_delay.value() as u32;
            m.record_delay = s.macros.record_delay.is_active();
            m.use_default_delay = s.macros.use_default_delay.is_active();
        }
        *s.macro_meta.borrow_mut() = Some(metas);
    };

    let s = state.clone();
    state.macros.name.connect_changed(move |_| edit_meta(&s));
    let s = state.clone();
    state.macros.mode.connect_changed(move |_| edit_meta(&s));
    let s = state.clone();
    state.macros.loops.connect_value_changed(move |_| edit_meta(&s));
    let s = state.clone();
    state
        .macros
        .default_delay
        .connect_value_changed(move |_| edit_meta(&s));
    let s = state.clone();
    state
        .macros
        .record_delay
        .connect_toggled(move |_| edit_meta(&s));
    let s = state.clone();
    state
        .macros
        .use_default_delay
        .connect_toggled(move |_| edit_meta(&s));

    // Operações sobre o evento selecionado na lista.
    let edit_selected = |s: &UiState, f: fn(&mut Vec<crate::macros::Event>, usize)| {
        let idx = *s.selected_macro.borrow();
        let copia_lida = { s.local_macros.borrow().clone() };
        let Some(mut all) = copia_lida else {
            return;
        };
        let mut eventos = crate::macros::decode(&all[idx]);
        if eventos.is_empty() {
            return;
        }
        let at = s.selected_event.borrow().to_owned().unwrap_or(0).min(eventos.len() - 1);
        f(&mut eventos, at);
        if let Some(slot) = crate::macros::encode(&eventos) {
            all[idx] = slot;
            *s.local_macros.borrow_mut() = Some(all);
            refresh_macro_view(s);
        } else {
            s.dashboard.status.set_label("Macro excedeu 200 bytes.");
        }
    };

    let s = state.clone();
    state.macros.up.connect_clicked(move |_| edit_selected(&s, |v, i| {
        if i > 0 {
            v.swap(i, i - 1);
        }
    }));
    let s = state.clone();
    state.macros.down.connect_clicked(move |_| edit_selected(&s, |v, i| {
        if i + 1 < v.len() {
            v.swap(i, i + 1);
        }
    }));
    let s = state.clone();
    state.macros.duplicate.connect_clicked(move |_| edit_selected(&s, |v, i| {
        if let Some(e) = v.get(i).copied() {
            v.insert(i + 1, e);
        }
    }));
    let s = state.clone();
    state.macros.insert_delay.connect_clicked(move |_| {
        let idx = *s.selected_macro.borrow();
        let delay = s.macros.default_delay.value() as u32;
        let copia_lida = { s.local_macros.borrow().clone() };
        let Some(mut all) = copia_lida else {
            return;
        };
        let mut eventos = crate::macros::decode(&all[idx]);
        let at = s.selected_event.borrow().to_owned().unwrap_or(eventos.len());
        eventos.insert(at.min(eventos.len()), crate::macros::Event::Delay(delay));
        if let Some(slot) = crate::macros::encode(&eventos) {
            all[idx] = slot;
            *s.local_macros.borrow_mut() = Some(all);
            refresh_macro_view(&s);
        }
    });
    let s = state.clone();
    state.macros.copy.connect_clicked(move |_| {
        let idx = *s.selected_macro.borrow();
        let copia_lida = { s.local_macros.borrow().clone() };
        let Some(all) = copia_lida else {
            return;
        };
        let eventos = crate::macros::decode(&all[idx]);
        let at = s.selected_event.borrow().to_owned().unwrap_or(0);
        *s.macro_clipboard.borrow_mut() = eventos.get(at).copied();
    });
    let s = state.clone();
    state.macros.paste.connect_clicked(move |_| {
        let Some(ev) = *s.macro_clipboard.borrow() else {
            return;
        };
        let idx = *s.selected_macro.borrow();
        let copia_lida = { s.local_macros.borrow().clone() };
        let Some(mut all) = copia_lida else {
            return;
        };
        let mut eventos = crate::macros::decode(&all[idx]);
        let at = s.selected_event.borrow().to_owned().unwrap_or(eventos.len());
        eventos.insert(at.min(eventos.len()), ev);
        if let Some(slot) = crate::macros::encode(&eventos) {
            all[idx] = slot;
            *s.local_macros.borrow_mut() = Some(all);
            refresh_macro_view(&s);
        }
    });

    let s = state.clone();
    state.macros.clear.connect_clicked(move |_| {
        let idx = *s.selected_macro.borrow();
        let copia_lida = { s.local_macros.borrow().clone() };
        let Some(mut all) = copia_lida else {
            return;
        };
        all[idx] = [0u8; crate::macros::SLOT_LEN];
        *s.selected_event.borrow_mut() = None;
        *s.local_macros.borrow_mut() = Some(all);
        refresh_macro_view(&s);
    });
    let s = state.clone();
    state.macros.cut.connect_clicked(move |_| {
        let idx = *s.selected_macro.borrow();
        let copia_lida = { s.local_macros.borrow().clone() };
        let Some(mut all) = copia_lida else {
            return;
        };
        let mut eventos = crate::macros::decode(&all[idx]);
        let at = s.selected_event.borrow().to_owned().unwrap_or(0);
        if at >= eventos.len() {
            return;
        }
        *s.macro_clipboard.borrow_mut() = Some(eventos[at]);
        eventos.remove(at);
        *s.selected_event.borrow_mut() = Some(at.saturating_sub(1));
        if let Some(slot) = crate::macros::encode(&eventos) {
            all[idx] = slot;
            *s.local_macros.borrow_mut() = Some(all);
            refresh_macro_view(&s);
        }
    });
    let s = state.clone();
    state.macros.edit_sel.connect_clicked(move |_| {
        let kind = s.macros.add_kind.active_id().unwrap_or_default();
        let value = s.macros.code.value() as u32;
        let ev = match kind.as_str() {
            "mouse_down" => crate::macros::Event::MouseDown(value as u8),
            "mouse_up" => crate::macros::Event::MouseUp(value as u8),
            "key_down" => crate::macros::Event::KeyDown(value as u8),
            "key_up" => crate::macros::Event::KeyUp(value as u8),
            "delay" => crate::macros::Event::Delay(value),
            _ => return,
        };
        let idx = *s.selected_macro.borrow();
        let copia_lida = { s.local_macros.borrow().clone() };
        let Some(mut all) = copia_lida else {
            return;
        };
        let mut eventos = crate::macros::decode(&all[idx]);
        let at = s.selected_event.borrow().to_owned().unwrap_or(0);
        if at >= eventos.len() {
            return;
        }
        eventos[at] = ev;
        if let Some(slot) = crate::macros::encode(&eventos) {
            all[idx] = slot;
            *s.local_macros.borrow_mut() = Some(all);
            refresh_macro_view(&s);
        }
    });

    let s = state.clone();
    state.macros.save.connect_clicked(move |_| {
        let nome = s.macros.name.text().to_string();
        let copias = {
            (s.local_macros.borrow().clone(), s.macro_meta.borrow().clone())
        };
        let (Some(slots), Some(metas)) = copias else {
            return;
        };
        match persistence::save_macros(&nome, &slots, &metas) {
            Ok(p) => s.dashboard.status.set_label(&format!("Biblioteca salva: {}", p.display())),
            Err(e) => s.dashboard.status.set_label(&e.to_string()),
        }
    });
    let s = state.clone();
    state.macros.load.connect_clicked(move |_| {
        let nome = s.macros.library_name.text().to_string();
        match persistence::load_macros(&nome) {
            Ok((slots, metas)) => {
                *s.local_macros.borrow_mut() = Some(slots.clone());
                *s.macro_slots.borrow_mut() = Some(slots);
                *s.macro_meta.borrow_mut() = Some(metas);
                refresh_macro_view(&s);
                s.dashboard.status.set_label("Biblioteca de macros carregada (não enviada ao mouse).");
            }
            Err(e) => s.dashboard.status.set_label(&e.to_string()),
        }
    });

    let s = state.clone();
    state.macros.apply.connect_clicked(move |_| {
        let copias = {
            (s.macro_slots.borrow().clone(), s.local_macros.borrow().clone())
        };
        let (Some(before), Some(after)) = copias else {
            return;
        };
        let mudou: Vec<usize> = (0..crate::macros::SLOTS)
            .filter(|&i| before[i] != after[i])
            .collect();
        if mudou.is_empty() {
            s.preview.set_label("Nenhuma macro alterada. Grave teclas com Record primeiro.");
            return;
        }
        if mudou.iter().all(|&i| crate::macros::decode(&after[i]).is_empty()) {
            s.dashboard
                .status
                .set_label("Macro vazia: grave eventos com Record antes de aplicar.");
            return;
        }
        let detalhes: Vec<String> = mudou
            .iter()
            .map(|i| format!("macro {} — {} evento(s)", i + 1, crate::macros::decode(&after[*i]).len()))
            .collect();
        let dialog = MessageDialog::builder()
            .transient_for(&s.window)
            .modal(true)
            .title("Aplicar macros")
            .message_type(MessageType::Question)
            .buttons(ButtonsType::OkCancel)
            .text(format!(
                "Isso enviará {} slot(s) de macro e um commit 0x08.\nBackup será salvo.\n\n{}",
                mudou.len(),
                detalhes.join("\n")
            ))
            .build();
        let s2 = s.clone();
        dialog.connect_response(move |dlg, resposta| {
            dlg.close();
            if resposta != ResponseType::Ok {
                return;
            }
            let (mut transport, _node) = match open_vendor() {
                Ok(v) => v,
                Err(e) => {
                    s2.dashboard.status.set_label(&e.to_string());
                    return;
                }
            };
            s2.dashboard.status.set_label("Aplicando macros…");
            match apply_macros(&mut transport, &before, &after, true, true, 8) {
                Ok(report) => {
                    s2.dashboard.status.set_label(if report.confirmed {
                        "Macros aplicadas e confirmadas por releitura."
                    } else {
                        "Macros enviadas, mas não confirmadas por releitura."
                    });
                    if report.confirmed {
                        *s2.macro_slots.borrow_mut() = Some(after.clone());
                    }
                    if report.needs_reconnect
                        && report
                            .outcomes
                            .iter()
                            .all(|o| o.status == OutcomeStatus::Sent)
                    {
                        s2.dashboard
                            .status
                            .set_label("Reenumeração USB para o firmware adotar as macros…");
                        match detection::usbfs_node()
                            .ok_or_else(|| M808Error::NotFound)
                            .and_then(|p| usb_reset(&p))
                        {
                            Ok(()) => {
                                std::thread::sleep(std::time::Duration::from_millis(400));
                                connect_clicked(&s2);
                                s2.dashboard.status.set_label(
                                    "Macros aplicadas; USB reenumerado. Atribua a macro a um botão na página Buttons.",
                                );
                            }
                            Err(e) => s2.dashboard.status.set_label(&format!(
                                "Macros enviadas, mas falhei ao reenumerar: {}",
                                e
                            )),
                        }
                    } else {
                        refresh_macro_view(&s2);
                    }
                }
                Err(e) => s2.dashboard.status.set_label(&e.to_string()),
            }
        });
        dialog.show();
    });

    let s = state.clone();
    state
        .lighting
        .color
        .connect_rgba_notify(move |_| {
            sync_spins_from_color(&s);
            edit(&s);
        });
    for spin in [
        state.lighting.r.clone(),
        state.lighting.g.clone(),
        state.lighting.b.clone(),
    ] {
        let s = state.clone();
        spin.connect_value_changed(move |_| {
            sync_color_from_spins(&s);
            edit(&s);
        });
    }
    let s = state.clone();
    state
        .lighting
        .brightness
        .connect_value_changed(move |_| edit(&s));
    let s = state.clone();
    state.lighting.effect.connect_changed(move |_| edit(&s));
    let s = state.clone();
    state.lighting.speed.connect_changed(move |_| edit(&s));

    let s = state.clone();
    state.apply.connect_clicked(move |_| {
        let (Some(real), Some(local)) = (s.config.borrow().clone(), s.local.borrow().clone())
        else {
            s.dashboard
                .status
                .set_label("Conecte e leia o mouse antes de aplicar.");
            return;
        };
        let plan = match ApplyPlan::from_diff(&real, &local) {
            Ok(p) => p,
            Err(e) => {
                s.preview.set_label(&e.to_string());
                return;
            }
        };
        if plan.changes.is_empty() {
            s.preview.set_label("Nenhuma alteração pendente.");
            return;
        }

        let detalhes: Vec<String> = plan
            .changes
            .iter()
            .map(|c| format!("0x{:04x} — {}", c.addr, c.label))
            .collect();
        let dialog = MessageDialog::builder()
            .transient_for(&s.window)
            .modal(true)
            .title("Aplicar configuração")
            .message_type(MessageType::Question)
            .buttons(ButtonsType::OkCancel)
            .text(format!(
                "Isso enviará {} comando(s) de escrita e commit ao mouse.\n\
                 Um backup do estado atual será salvo em ~/.config/m808-control/backups/.\n\
                 A aplicação será verificada por releitura.\n\n{}\n\n\
                 Se o polling mudou, reconecte o mouse depois.",
                plan.changes.len(),
                detalhes.join("\n")
            ))
            .build();

        let s2 = s.clone();
        let real2 = real.clone();
        let local2 = local.clone();
        let plan2 = plan.clone();
        dialog.connect_response(move |dlg, resposta| {
            dlg.close();
            if resposta != ResponseType::Ok {
                s2.preview.set_label("Aplicação cancelada. Nada foi enviado.");
                return;
            }
            let (mut transport, _node) = match open_vendor() {
                Ok(v) => v,
                Err(e) => {
                    s2.dashboard.status.set_label(&e.to_string());
                    return;
                }
            };
            s2.dashboard.status.set_label("Aplicando… (escrita + commit + releitura)");
            match apply_plan(&mut transport, &plan2, &real2, &local2, true, true, 8) {
                Ok(report) => {
                    let msg = if report.confirmed {
                        "Aplicado e confirmado por releitura."
                    } else {
                        "Comandos enviados, mas não confirmados por releitura."
                    };
                    s2.dashboard.status.set_label(msg);
                    let passos: Vec<String> = report
                        .outcomes
                        .iter()
                        .map(|o| format!("{}: {:?}", o.label, o.status))
                        .collect();
                    s2.preview.set_label(&format!(
                        "{}\n\n{}",
                        report.message,
                        passos.join("\n")
                    ));
                    if report.needs_reconnect
                        && report
                            .outcomes
                            .iter()
                            .all(|o| o.status == OutcomeStatus::Sent)
                    {
                        s2.dashboard
                            .status
                            .set_label("Reenumeração USB para o sensor adotar DPI/polling…");
                        match detection::usbfs_node()
                            .ok_or_else(|| M808Error::NotFound)
                            .and_then(|p| usb_reset(&p))
                        {
                            Ok(()) => {
                                std::thread::sleep(std::time::Duration::from_millis(400));
                                connect_clicked(&s2);
                                s2.dashboard.status.set_label(
                                    "Aplicado e USB reenumerado — DPI/polling ativos agora.",
                                );
                            }
                            Err(e) => s2.dashboard.status.set_label(&format!(
                                "Escrita enviada, mas falhei ao reenumerar: {}",
                                e
                            )),
                        }
                    }
                    if let Some(verified) = report.verified {
                        update_views(&s2, &verified);
                        *s2.config.borrow_mut() = Some(verified.clone());
                        *s2.local.borrow_mut() = Some(verified);
                        refresh_pending(&s2);
                        s2.header_status.set_label("0 alterações pendentes");
                    }
                }
                Err(e) => s2.dashboard.status.set_label(&e.to_string()),
            }
        });
        dialog.show();
    });
}

fn build_dashboard() -> (Box, Dashboard) {
    let page = Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(16)
        .css_classes(["m808-page"])
        .build();

    let (head, head_box) = card("Visão geral", Some("Dados lidos do mouse — não simulados"));
    head_box.append(&badge("LEITURA REAL DO MOUSE", "m808-badge-ok"));
    let status = text("Procurando o mouse…", "m808-subtitle");
    head_box.append(&status);
    page.append(&head);

    // 2x2 em vez de 4 em uma linha: evita transbordo em janelas estreitas.
    let grid1 = Box::builder().orientation(Orientation::Horizontal).spacing(14).build();
    let (c1, b1) = card("Perfil", None);
    let profile = text("—", "m808-value");
    b1.append(&profile);
    let (c2, b2) = card("DPI ativo", None);
    let dpi = text("—", "m808-value");
    b2.append(&dpi);
    grid1.append(&c1);
    grid1.append(&c2);

    let grid2 = Box::builder().orientation(Orientation::Horizontal).spacing(14).build();
    let (c3, b3) = card("Polling gravado", None);
    let polling = text("—", "m808-value");
    b3.append(&polling);
    let (c4, b4) = card("RGB", None);
    let rgb = text("—", "m808-value");
    b4.append(&rgb);
    grid2.append(&c3);
    grid2.append(&c4);

    page.append(&grid1);
    page.append(&grid2);

    let (summary_frame, summary_box) = card("Resumo", None);
    let summary = text("Aguardando leitura.", "m808-subtitle");
    summary_box.append(&summary);
    let pending = text("0 alterações pendentes", "m808-warning");
    summary_box.append(&pending);
    page.append(&summary_frame);

    let (preview_frame, preview_box) = card("Prévia de aplicação", Some("Nenhum comando é enviado ao mouse"));
    let preview = text("Clique em Aplicar para ver os pacotes exatos (dry-run).", "m808-subtitle");
    preview_box.append(&preview);
    page.append(&preview_frame);

    (
        page,
        Dashboard {
            status,
            profile,
            dpi,
            polling,
            rgb,
            summary,
            pending,
            preview,
        },
    )
}

fn build_dpi_page() -> (Box, DpiView) {
    let page = Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(16)
        .css_classes(["m808-page"])
        .build();
    let (frame, inner) = card("DPI", Some("5 estágios — edição local com prévia"));
    inner.append(&badge("PREVIA / SEM ENVIO", "m808-badge-warn"));
    let stages = text("Clique em Conectar para ler os estágios.", "m808-subtitle");
    inner.append(&stages);

    let cpi_values = crate::validation::all_dpi_values();
    let mut combos = Vec::new();
    let mut toggles = Vec::new();
    for i in 0..5 {
        let row = Box::builder().orientation(Orientation::Horizontal).spacing(10).build();
        let toggle = CheckButton::with_label(&format!("DPI {}", i + 1));
        toggle.set_active(true);
        let combo = ComboBoxText::new();
        for cpi in &cpi_values {
            combo.append(Some(&cpi.to_string()), &format!("{} CPI", cpi));
        }
        combo.set_sensitive(false);
        row.append(&toggle);
        row.append(&combo);
        inner.append(&row);
        combos.push(combo);
        toggles.push(toggle);
    }

    let poll_row = Box::builder().orientation(Orientation::Horizontal).spacing(10).build();
    poll_row.append(&text("Polling:", "m808-subtitle"));
    let polling = ComboBoxText::new();
    for (id, label) in [("8", "125 Hz"), ("4", "250 Hz"), ("2", "500 Hz"), ("1", "1000 Hz")] {
        polling.append(Some(id), label);
    }
    polling.set_sensitive(false);
    poll_row.append(&polling);
    inner.append(&poll_row);

    page.append(&frame);
    (
        page,
        DpiView {
            stages,
            combos,
            toggles,
            polling,
        },
    )
}

fn refresh_button_hints(state: &UiState) {
    for (combo, hint) in state.buttons.combos.iter().zip(state.buttons.current.iter()) {
        let id = combo.active_id().unwrap_or_default();
        let texto = if let Ok(i) = id.parse::<usize>() {
            match crate::buttons::ACTIONS.get(i) {
                Some(a) => {
                    let bytes = if a.bytes[0] == 0x91 {
                        let slot = state
                            .buttons
                            .macro_slot
                            .active_id()
                            .and_then(|v| v.parse::<u8>().ok())
                            .unwrap_or(0);
                        let mode = match state.buttons.macro_mode.active_id().as_deref() {
                            Some("held") => crate::macros::MacroMode::WhileHeld,
                            Some("toggle") => crate::macros::MacroMode::Toggle,
                            _ => crate::macros::MacroMode::Loop,
                        };
                        let loops = state.buttons.macro_loops.value() as u32;
                        crate::macros::binding(slot, mode, loops)
                    } else {
                        a.bytes
                    };
                    format!(
                        "{} · {:02x} {:02x} {:02x} {:02x}",
                        a.hint, bytes[0], bytes[1], bytes[2], bytes[3]
                    )
                }
                None => "—".to_string(),
            }
        } else {
            "—".to_string()
        };
        hint.set_label(&texto);
    }
}

fn refresh_profiles_view(state: &UiState) {
    let copia_lida = { state.profiles_data.borrow().clone() };
    let Some(lista) = copia_lida else {
        state.profiles.detail.set_label("Perfis não lidos.");
        return;
    };
    let ativo = state
        .config
        .borrow()
        .as_ref()
        .map(|c| c.active_profile)
        .unwrap_or(0);
    let linhas: Vec<String> = lista
        .iter()
        .map(|p| {
            let dpi: Vec<String> = p
                .stages
                .iter()
                .map(|s| {
                    s.cpi
                        .map(|c| c.to_string())
                        .unwrap_or_else(|| "?".to_string())
                })
                .collect();
            format!(
                "Perfil {} — {} | polling byte 0x{:02x} | RGB #{:02X}{:02X}{:02X} | DPI {} | {} botões{}",
                p.index + 1,
                dpi.join("/"),
                p.polling,
                p.lighting.r,
                p.lighting.g,
                p.lighting.b,
                p.stages.len(),
                p.buttons.len(),
                if p.index == ativo { "  ← ativo" } else { "" }
            )
        })
        .collect();
    state
        .profiles
        .detail
        .set_label(&format!("{} perfil(is) onboard\n\n{}", lista.len(), linhas.join("\n")));
}

pub(crate) fn build_profiles_page() -> (Box, ProfilesView) {
    let page = Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(16)
        .css_classes(["m808-page"])
        .build();
    let (frame, inner) = card("Profiles", Some("5 perfis onboard + perfis locais em JSON"));

    let list = ListBox::new();
    for i in 0..5 {
        let row = gtk::ListBoxRow::new();
        row.set_widget_name(&i.to_string());
        row.set_child(Some(&text(&format!("Perfil {}", i + 1), "")));
        list.append(&row);
    }
    inner.append(&list);
    let detail = text("Perfis não lidos.", "m808-subtitle");
    inner.append(&detail);

    let activate = Button::with_label("Ativar perfil selecionado");
    activate.add_css_class("m808-primary");
    activate.set_sensitive(false);
    inner.append(&activate);

    let local_row = Box::builder().orientation(Orientation::Horizontal).spacing(10).build();
    let name = Entry::new();
    name.set_placeholder_text(Some("nome-do-perfil"));
    local_row.append(&name);
    let save = Button::with_label("Salvar local");
    let load = Button::with_label("Carregar local");
    local_row.append(&save);
    local_row.append(&load);
    inner.append(&local_row);
    inner.append(&text(
        "Salvar/carregar usa ~/.config/m808-control/profiles/ com schema versionado.",
        "m808-subtitle",
    ));

    page.append(&frame);
    (
        page,
        ProfilesView {
            list,
            detail,
            activate,
            name,
            save,
            load,
        },
    )
}

/// Mapeia um keyval GDK para o usage HID gravado na macro.
fn key_usage(key: gtk::gdk::Key) -> Option<u8> {
    crate::macros::char_to_usage(key.to_unicode()?)
}

/// Grava um evento de teclado na macro selecionada enquanto `record` estiver ativo.
fn record_key(state: &UiState, key: gtk::gdk::Key, down: bool) {
    if !*state.recording.borrow() {
        return;
    }
    let Some(usage) = key_usage(key) else {
        return;
    };
    let agora = std::time::Instant::now();
    let mut delay_ms = None;
    if let Some(anterior) = *state.last_key_time.borrow() {
        let passado = agora.duration_since(anterior).as_millis() as u32;
        if passado >= 10 {
            let meta = state
                .macro_meta
                .borrow()
                .as_ref()
                .and_then(|v| v.get(*state.selected_macro.borrow()))
                .cloned()
                .unwrap_or_default();
            if meta.record_delay {
                delay_ms = Some(if meta.use_default_delay {
                    meta.default_delay
                } else {
                    (passado / 10) * 10
                });
            }
        }
    }
    *state.last_key_time.borrow_mut() = Some(agora);

    let idx = *state.selected_macro.borrow();
    let copia_lida = { state.local_macros.borrow().clone() };
    let Some(mut all) = copia_lida else {
        return;
    };
    let mut eventos = crate::macros::decode(&all[idx]);
    if let Some(ms) = delay_ms {
        eventos.push(crate::macros::Event::Delay(ms));
    }
    eventos.push(if down {
        crate::macros::Event::KeyDown(usage)
    } else {
        crate::macros::Event::KeyUp(usage)
    });
    if let Some(slot) = crate::macros::encode(&eventos) {
        all[idx] = slot;
        *state.local_macros.borrow_mut() = Some(all);
        refresh_macro_view(state);
    }
}

fn refresh_macro_view(state: &UiState) {
    let idx = *state.selected_macro.borrow();
    // Copias owned: atualizar widgets dispara sinais que reentram nesta função.
    let copia_slots = { state.local_macros.borrow().clone() };
    let Some(all) = copia_slots.as_ref() else {
        return;
    };
    let eventos = crate::macros::decode(&all[idx]);
    while let Some(child) = state.macros.events.first_child() {
        state.macros.events.remove(&child);
    }
    if eventos.is_empty() {
        let row = gtk::ListBoxRow::new();
        row.set_widget_name("none");
        row.set_child(Some(&text(&format!("Macro {} — vazia", idx + 1), "m808-subtitle")));
        state.macros.events.append(&row);
    } else {
        for (i, ev) in eventos.iter().enumerate() {
            let row = gtk::ListBoxRow::new();
            row.set_widget_name(&i.to_string());
            row.set_child(Some(&text(
                &format!("{}. {}", i + 1, crate::macros::event_label(*ev)),
                "",
            )));
            state.macros.events.append(&row);
        }
    }
    let copia_metas = { state.macro_meta.borrow().clone() };
    if let Some(metas) = copia_metas.as_ref() {
        if let Some(m) = metas.get(idx) {
            state.macros.name.set_text(&m.name);
            let mode_id = match m.mode {
                crate::macros::MacroMode::Loop => "loop",
                crate::macros::MacroMode::WhileHeld => "held",
                crate::macros::MacroMode::Toggle => "toggle",
            };
            state.macros.mode.set_active_id(Some(mode_id));
            state.macros.loops.set_value(m.loops as f64);
            state.macros.default_delay.set_value(m.default_delay as f64);
            state.macros.record_delay.set_active(m.record_delay);
            state.macros.use_default_delay.set_active(m.use_default_delay);
        }
    }
    let copia_real = { state.macro_slots.borrow().clone() };
    let mudou = match (copia_real.as_ref(), copia_slots.as_ref()) {
        (Some(a), Some(b)) => a != b,
        _ => false,
    };
    state.macros.apply.set_sensitive(mudou);
}

pub(crate) fn build_macros_page() -> (Box, MacrosView) {
    let page = Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(12)
        .css_classes(["m808-page"])
        .build();
    page.append(&text(
        "Macro Manager — selecione uma macro à esquerda e edite os eventos à direita.",
        "m808-subtitle",
    ));

    let main = Box::builder().orientation(Orientation::Horizontal).spacing(14).build();

    // Coluna esquerda: "Assign Macro" (nomes), como no software original.
    let (left_frame, left) = card("Assign Macro", Some("15 macros"));
    left_frame.set_width_request(250);

    let list = ListBox::new();
    for i in 0..crate::macros::SLOTS {
        let row = gtk::ListBoxRow::new();
        row.set_widget_name(&i.to_string());
        row.set_child(Some(&text(&format!("Macro {}", i + 1), "")));
        list.append(&row);
    }
    left.append(&list);

    let left_buttons = Box::builder().orientation(Orientation::Horizontal).spacing(8).build();
    let new_macro = Button::with_label("+ Nova");
    // O "-" reaproveita "Limpar slot" (apaga a macro selecionada).
    let clear = Button::with_label("- Excluir");
    left_buttons.append(&new_macro);
    left_buttons.append(&clear);
    left.append(&left_buttons);
    main.append(&left_frame);

    // Coluna direita: "Key Combination" + Record/Stop/Repeat/Delay.
    let (right_frame, right) = card("Key Combination", None);
    right.set_hexpand(true);

    let top = Box::builder().orientation(Orientation::Horizontal).spacing(8).build();
    let name = Entry::new();
    name.set_placeholder_text(Some("nome da macro"));
    let record = ToggleButton::with_label("Record");
    let stop = Button::with_label("Stop");
    let save = Button::with_label("Save");
    top.append(&name);
    top.append(&record);
    top.append(&stop);
    top.append(&save);
    right.append(&top);

    let opts = Box::builder().orientation(Orientation::Horizontal).spacing(10).build();
    let record_delay = CheckButton::with_label("Gravar delay automático");
    record_delay.set_active(true);
    let default_delay = SpinButton::with_range(1.0, 65535.0, 1.0);
    default_delay.set_digits(0);
    default_delay.set_value(10.0);
    let use_default_delay = CheckButton::with_label("Delay fixo");
    use_default_delay.set_active(true);
    opts.append(&record_delay);
    opts.append(&text("Delay (ms):", "m808-subtitle"));
    opts.append(&default_delay);
    opts.append(&use_default_delay);
    right.append(&opts);

    let repeat_row = Box::builder().orientation(Orientation::Horizontal).spacing(10).build();
    let mode = ComboBoxText::new();
    for (id, label) in [("loop", "Repeat"), ("held", "Repeat until key release"), ("toggle", "Repeat until key press")] {
        mode.append(Some(id), label);
    }
    mode.set_active(Some(0));
    let loops = SpinButton::with_range(1.0, 255.0, 1.0);
    loops.set_digits(0);
    loops.set_value(1.0);
    repeat_row.append(&text("Repeat:", "m808-subtitle"));
    repeat_row.append(&loops);
    repeat_row.append(&mode);
    right.append(&repeat_row);

    let events = ListBox::new();
    events.set_vexpand(true);
    right.append(&events);

    let insert_row = Box::builder().orientation(Orientation::Horizontal).spacing(8).build();
    let add_kind = ComboBoxText::new();
    for (id, label) in [
        ("mouse_down", "Mouse ↓"),
        ("mouse_up", "Mouse ↑"),
        ("key_down", "Tecla ↓"),
        ("key_up", "Tecla ↑"),
        ("delay", "Delay (ms)"),
    ] {
        add_kind.append(Some(id), label);
    }
    add_kind.set_active(Some(0));
    let code = SpinButton::with_range(0.0, 65535.0, 1.0);
    code.set_digits(0);
    let add = Button::with_label("Inserir evento");
    insert_row.append(&add_kind);
    insert_row.append(&code);
    insert_row.append(&add);
    right.append(&insert_row);

    let edit_row = Box::builder().orientation(Orientation::Horizontal).spacing(6).build();
    let up = Button::with_label("↑ Mover");
    let down = Button::with_label("↓ Mover");
    let duplicate = Button::with_label("Duplicar");
    let insert_delay = Button::with_label("Inserir delay");
    let edit_sel = Button::with_label("Edit");
    let copy = Button::with_label("Copiar");
    let cut = Button::with_label("Recortar");
    let paste = Button::with_label("Colar");
    let remove = Button::with_label("Excluir");
    for b in [&up, &down, &duplicate, &insert_delay, &edit_sel, &copy, &cut, &paste, &remove] {
        edit_row.append(b);
    }
    right.append(&edit_row);

    let bottom = Box::builder().orientation(Orientation::Horizontal).spacing(8).build();
    let library_name = Entry::new();
    library_name.set_placeholder_text(Some("biblioteca para carregar"));
    let load = Button::with_label("Load");
    let apply = Button::with_label("OK / Aplicar ao mouse");
    apply.add_css_class("m808-primary");
    apply.set_sensitive(false);
    bottom.append(&library_name);
    bottom.append(&load);
    bottom.append(&apply);
    right.append(&bottom);

    main.append(&right_frame);
    page.append(&main);
    page.append(&text(
        "No Wayland a gravação captura teclas apenas com esta janela em foco (sem hook global).",
        "m808-subtitle",
    ));

    (
        page,
        MacrosView {
            slots: list,
            events,
            add_kind,
            code,
            add,
            new_macro,
            stop,
            remove,
            up,
            down,
            duplicate,
            insert_delay,
            copy,
            cut,
            paste,
            edit_sel,
            clear,
            apply,
            name,
            mode,
            loops,
            default_delay,
            record_delay,
            use_default_delay,
            library_name,
            save,
            load,
            record,
        },
    )
}

pub(crate) fn build_buttons_page() -> (Box, ButtonsView) {
    let page = Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(16)
        .css_classes(["m808-page"])
        .build();
    let (frame, inner) = card(
        "Buttons",
        Some("Códigos documentados; slot 3 desconhecido fica bloqueado"),
    );
    inner.append(&badge("PREVIA / SEM ENVIO", "m808-badge-warn"));
    inner.append(&text(
        "Ações agrupadas por categoria. O texto à direita mostra o código real que será gravado.",
        "m808-subtitle",
    ));

    let mut combos = Vec::new();
    let mut current = Vec::new();
    for label in crate::buttons::SLOT_LABELS.iter() {
        let row = Box::builder().orientation(Orientation::Horizontal).spacing(12).build();
        row.append(&text(label, "m808-subtitle"));
        let combo = ComboBoxText::new();
        for (j, action) in crate::buttons::ACTIONS.iter().enumerate() {
            combo.append(
                Some(&j.to_string()),
                &format!("{} · {}", action.category.name(), action.name),
            );
        }
        // Slot 3 e slots vagos só são habilitados se o valor lido for reconhecido.
        combo.set_sensitive(false);
        row.append(&combo);
        let hint = text("—", "m808-muted");
        row.append(&hint);
        inner.append(&row);
        combos.push(combo);
        current.push(hint);
    }
    let macro_row = Box::builder().orientation(Orientation::Horizontal).spacing(10).build();
    macro_row.append(&text("Macro atribuída:", "m808-subtitle"));
    let macro_slot = ComboBoxText::new();
    for i in 0..crate::macros::SLOTS {
        macro_slot.append(Some(&i.to_string()), &format!("Macro {}", i + 1));
    }
    macro_slot.set_active(Some(0));
    macro_row.append(&macro_slot);
    let macro_mode = ComboBoxText::new();
    for (id, label) in [("loop", "N vezes"), ("held", "Enquanto segurado"), ("toggle", "Alternar")] {
        macro_mode.append(Some(id), label);
    }
    macro_mode.set_active(Some(0));
    macro_row.append(&macro_mode);
    let macro_loops = SpinButton::with_range(1.0, 255.0, 1.0);
    macro_loops.set_digits(0);
    macro_row.append(&macro_loops);
    macro_row.append(&text("(loops só valem para 'N vezes')", "m808-muted"));
    inner.append(&macro_row);

    page.append(&frame);
    (
        page,
        ButtonsView {
            combos,
            current,
            macro_slot,
            macro_mode,
            macro_loops,
        },
    )
}

fn build_lighting_page() -> (Box, LightingView) {
    let page = Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(16)
        .css_classes(["m808-page"])
        .build();
    let (frame, inner) = card(
        "Lighting",
        Some("Roda de cor, efeitos e brilho — aplicação com confirmação"),
    );
    inner.append(&badge("PREVIA / SEM ENVIO", "m808-badge-warn"));
    let detail = text(
        "Efeitos derivados do driver RDCfg/Dragonize; não validados visualmente neste M808.",
        "m808-subtitle",
    );
    inner.append(&detail);

    let color = ColorDialogButton::new(None);
    color.set_rgba(&gtk::gdk::RGBA::new(1.0, 0.0, 0.0, 1.0));
    color.set_sensitive(false);
    let color_row = Box::builder().orientation(Orientation::Horizontal).spacing(12).build();
    color_row.append(&text("Cor:", "m808-subtitle"));
    color_row.append(&color);
    inner.append(&color_row);

    let controls = Box::builder().orientation(Orientation::Horizontal).spacing(12).build();
    let r = SpinButton::with_range(0.0, 255.0, 1.0);
    let g = SpinButton::with_range(0.0, 255.0, 1.0);
    let b = SpinButton::with_range(0.0, 255.0, 1.0);
    let brightness = SpinButton::with_range(1.0, 3.0, 1.0);
    for (label, spin) in [("R", &r), ("G", &g), ("B", &b), ("Brilho", &brightness)] {
        spin.set_sensitive(false);
        let col = Box::builder().orientation(Orientation::Vertical).spacing(4).build();
        col.append(&text(label, "m808-subtitle"));
        col.append(spin);
        controls.append(&col);
    }
    inner.append(&controls);

    let effects_row = Box::builder().orientation(Orientation::Horizontal).spacing(12).build();
    effects_row.append(&text("Efeito:", "m808-subtitle"));
    let effect = ComboBoxText::new();
    for (i, e) in crate::lighting::EFFECTS.iter().enumerate() {
        effect.append(Some(&i.to_string()), e.name);
    }
    effect.set_sensitive(false);
    effects_row.append(&effect);
    effects_row.append(&text("Velocidade:", "m808-subtitle"));
    let speed = ComboBoxText::new();
    for (label, byte) in crate::lighting::SPEEDS {
        speed.append(Some(&byte.to_string()), label);
    }
    speed.set_sensitive(false);
    effects_row.append(&speed);
    inner.append(&effects_row);

    page.append(&frame);
    (
        page,
        LightingView {
            detail,
            r,
            g,
            b,
            brightness,
            effect,
            speed,
            color,
        },
    )
}

fn build_device_page() -> Box {
    let page = Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(16)
        .css_classes(["m808-page"])
        .build();
    let (frame, inner) = card("Dispositivo", Some("Identificação confirmada por USB"));
    for line in [
        "VID:PID — 04d9:fc5f (Holtek Semiconductor)",
        "Produto USB — USB Gaming Mouse",
        "bcdDevice — 0x0120 (revisão USB, NÃO é firmware)",
        "Caminho — Bus 001, dispositivo 002, porta 1-2",
        "Interfaces — 3 HID; configuração na interface 2 (página 0xffa0)",
        "Driver — hid-generic; /dev/hidraw0..2",
        "Permissões — 660 root:wheel (regra udev restrita)",
        "Serial/firmware — não disponíveis",
    ] {
        inner.append(&text(line, "m808-subtitle"));
    }
    page.append(&frame);

    let (cap_frame, cap_box) = card("Capacidades", Some("Nível de evidência"));
    for c in crate::capabilities::CAPABILITIES {
        let mark = match c.evidence {
            crate::capabilities::Evidence::ConfirmedLocal => "✓",
            crate::capabilities::Evidence::Strong => "~",
            crate::capabilities::Evidence::Hypothesis => "?",
            crate::capabilities::Evidence::Unknown => "·",
            crate::capabilities::Evidence::Unsupported => "×",
        };
        cap_box.append(&text(
            &format!("{} {} — {}", mark, c.name, c.note),
            "m808-subtitle",
        ));
    }
    page.append(&cap_frame);
    page
}

fn build_settings_page() -> Box {
    let page = Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(16)
        .css_classes(["m808-page"])
        .build();
    let (frame, inner) = card("Settings", Some("Preferências e sobre"));
    let _accent = (theme::ACCENT, theme::ACCENT_HOVER);
    for line in [
        "Idioma: Português brasileiro (English planejado).",
        "Tema: AMOLED escuro; accent registrado no CSS.",
        "Offline: nenhuma função exige internet.",
        "Telemetria: desabilitada.",
        "Inicialização automática: desabilitada.",
        "M808 Control é um projeto independente. Não é afiliado, patrocinado ou oficialmente associado à Redragon.",
    ] {
        inner.append(&text(line, "m808-subtitle"));
    }
    page.append(&frame);
    page
}

fn placeholder(title: &str, reason: &str) -> Box {
    let page = Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(16)
        .css_classes(["m808-page"])
        .build();
    let (frame, inner) = card(title, Some("Não habilitado nesta fase"));
    inner.append(&badge("NÃO CONFIRMADO", "m808-badge-off"));
    inner.append(&text(reason, "m808-subtitle"));
    page.append(&frame);
    page
}
