//! Binário de entrada: GUI, capacidades e despejos somente leitura do mouse.

use m808_control::apply::{apply_macros, apply_plan, ApplyPlan};
use m808_control::device::DeviceManager;
use m808_control::macros::{self, Event, MacroMode};
use m808_control::transport::{usb_reset, HidrawTransport};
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
                        let nome = if let Some((slot, _, _)) =
                            m808_control::macros::parse_binding(*b)
                        {
                            format!("Macro {}", slot + 1)
                        } else {
                            m808_control::buttons::index_of(*b)
                                .map(|i| m808_control::buttons::ACTIONS[i].name.to_string())
                                .unwrap_or_else(|| "código desconhecido".to_string())
                        };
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
        Some("--test-macro") => {
            // TESTE CONTROLADO: grava uma macro conhecida (A, espaço) no slot 1
            // e a atribui ao botão 8 com Repeat=3. Exige confirmação do usuário.
            print!("Isso vai GRAVAR no mouse: macro 1 = A, espaço (300ms) e botão 8 = macro 1x3. Continuar? [s/N] ");
            use std::io::Write;
            let _ = std::io::stdout().flush();
            let mut resposta = String::new();
            if std::io::stdin().read_line(&mut resposta).is_err()
                || !resposta.trim().eq_ignore_ascii_case("s")
            {
                println!("Cancelado.");
                return;
            }
            let resultado = (|| -> Result<(), String> {
                let mut d = open()?;
                let cfg = d.read_config().map_err(|e| e.to_string())?;
                let slots = d.read_macros().map_err(|e| e.to_string())?;

                let mut depois_macros = slots.clone();
                depois_macros[0] = macros::encode(&[
                    Event::KeyDown(0x04),
                    Event::Delay(300),
                    Event::KeyUp(0x04),
                    Event::Delay(300),
                    Event::KeyDown(0x2c),
                    Event::Delay(300),
                    Event::KeyUp(0x2c),
                ])
                .ok_or_else(|| "falha ao codificar macro".to_string())?;

                let mut depois_cfg = cfg.clone();
                depois_cfg.profiles[0].buttons[7] = macros::binding(0, MacroMode::Loop, 3);
                let plano = ApplyPlan::from_diff(&cfg, &depois_cfg).map_err(|e| e.to_string())?;

                let r1 = apply_macros(&mut d.transport, &slots, &depois_macros, true, true, 8)
                    .map_err(|e| e.to_string())?;
                println!("macro: {} (confirmada={})", r1.message, r1.confirmed);
                let r2 = apply_plan(
                    &mut d.transport,
                    &plano,
                    &cfg,
                    &depois_cfg,
                    true,
                    true,
                    8,
                )
                .map_err(|e| e.to_string())?;
                println!("botão: {} (confirmado={})", r2.message, r2.confirmed);
                let node = detection::usbfs_node().ok_or_else(|| "usbfs não encontrado".to_string())?;
                usb_reset(&node).map_err(|e| e.to_string())?;
                println!("USB reenumerado. Pressione o botão 8 com um editor de texto em foco.");
                Ok(())
            })();
            if let Err(e) = resultado {
                eprintln!("erro: {}", e);
                std::process::exit(1);
            }
        }
        Some("--fix-macro-button") => {
            // Ajuste pontual pedido pelo usuário: macro 1 no botão 8 (modo
            // "enquanto segurado") e botão 7 de volta para DPI-.
            let resultado = (|| -> Result<(), String> {
                let mut d = open()?;
                let cfg = d.read_config().map_err(|e| e.to_string())?;
                let mut depois = cfg.clone();
                depois.profiles[0].buttons[6] = [0x89, 0, 0, 0]; // DPI-
                depois.profiles[0].buttons[7] = macros::binding(0, MacroMode::WhileHeld, 1);
                let plano = ApplyPlan::from_diff(&cfg, &depois).map_err(|e| e.to_string())?;
                let r = apply_plan(&mut d.transport, &plano, &cfg, &depois, true, true, 8)
                    .map_err(|e| e.to_string())?;
                println!("botões: {} (confirmado={})", r.message, r.confirmed);
                let node = detection::usbfs_node().ok_or_else(|| "usbfs não encontrado".to_string())?;
                usb_reset(&node).map_err(|e| e.to_string())?;
                println!("USB reenumerado.");
                Ok(())
            })();
            if let Err(e) = resultado {
                eprintln!("erro: {}", e);
                std::process::exit(1);
            }
        }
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
            println!("Teste: --test-macro (GRAVA no mouse, pede confirmação)");
            println!("Projeto independente, não afiliado à Redragon.");
        }
        Some(other) => {
            eprintln!("Opção desconhecida: {}", other);
            std::process::exit(1);
        }
    }
}
