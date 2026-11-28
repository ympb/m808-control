//! Binário de entrada. Neste estágio não abre o dispositivo nem inicializa a GUI.

use m808_control::{capabilities, PROJECT_NAME, VERSION};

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
        Some("--help") | Some("-h") | None => {
            println!("{} {}", PROJECT_NAME, VERSION);
            println!("Use --gui para abrir a interface, --capabilities para ver o estado das funções.");
            println!("Projeto independente, não afiliado à Redragon.");
        }
        Some(other) => {
            eprintln!("Opção desconhecida: {}", other);
            std::process::exit(1);
        }
    }
}
