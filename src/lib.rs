//! M808 Control — backend para Redragon Storm M808 (04d9:fc5f).
//!
//! Estado real, enviado, confirmado, local, pendente e desconhecido são
//! distintos. Nenhuma função de escrita é executada sem validação e autorização.

pub mod apply;
pub mod buttons;
pub mod capabilities;
pub mod detection;
pub mod device;
pub mod error;
pub mod gui;
pub mod lighting;
pub mod macros;
pub mod mock;
pub mod persistence;
pub mod protocol;
pub mod queue;
pub mod state;
pub mod transport;
pub mod validation;

/// Nome exibido igual ao software original, conforme solicitado.
/// O nome do pacote/repositório continua `m808-control`.
pub const PROJECT_NAME: &str = "REDRAGON Gaming Mouse";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
