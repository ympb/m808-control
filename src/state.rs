//! Estado explícito: real / enviado / confirmado / local / pendente / desconhecido.
//! Regra 9 do master prompt: nunca confundir esses estados.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DpiStage {
    pub enabled: bool,
    /// None = código de registro não reconhecido pela tabela validada.
    pub cpi: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lighting {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub mode: u8,
    pub speed: u8,
    pub variant: u8,
    pub brightness: u8,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProfileConfig {
    pub index: u8,
    pub active_stage: u8,
    pub stages: Vec<DpiStage>,
    pub polling: u8,
    pub lighting: Lighting,
    pub buttons: Vec<[u8; 4]>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DeviceConfig {
    pub active_profile: u8,
    pub profiles: Vec<ProfileConfig>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Origin {
    Real,
    Sent,
    Confirmed,
    Local,
    Pending,
    Unknown,
    Simulated,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Observed<T> {
    pub value: Option<T>,
    pub origin: Origin,
}

impl<T> Default for Observed<T> {
    fn default() -> Self {
        Self {
            value: None,
            origin: Origin::Unknown,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Connection {
    #[default]
    Disconnected,
    Detected,
    Connecting,
    ConnectedReadOnly,
    ConnectedWritable,
    Busy,
    PermissionDenied,
    Unsupported,
    Error,
}

#[derive(Clone, Debug, Default)]
pub struct AppState {
    pub connection: Connection,
    /// Valor lido diretamente do mouse.
    pub real: Observed<DeviceConfig>,
    /// Valor confirmado por nova leitura após uma escrita.
    pub confirmed: Observed<DeviceConfig>,
    /// Configuração editada localmente (ainda não aplicada).
    pub local: Observed<DeviceConfig>,
    /// Configuração enviada ao dispositivo, sem confirmação.
    pub sent: Observed<DeviceConfig>,
    pub last_error: Option<String>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            connection: Connection::Disconnected,
            ..Default::default()
        }
    }

    pub fn set_real(&mut self, cfg: DeviceConfig) {
        self.real = Observed {
            value: Some(cfg.clone()),
            origin: Origin::Real,
        };
        // Uma leitura real é também o estado local inicial.
        if self.local.value.is_none() {
            self.local = Observed {
                value: Some(cfg),
                origin: Origin::Local,
            };
        }
    }

    pub fn edit_local(&mut self, cfg: DeviceConfig) {
        self.local = Observed {
            value: Some(cfg),
            origin: Origin::Local,
        };
    }

    pub fn has_pending(&self) -> bool {
        match (&self.real.value, &self.local.value) {
            (Some(r), Some(l)) => r != l,
            _ => self.local.value.is_some(),
        }
    }

    pub fn mark_sent(&mut self) {
        if let Some(cfg) = self.local.value.clone() {
            self.sent = Observed {
                value: Some(cfg),
                origin: Origin::Sent,
            };
        }
    }

    pub fn mark_confirmed(&mut self, cfg: DeviceConfig) {
        self.confirmed = Observed {
            value: Some(cfg.clone()),
            origin: Origin::Confirmed,
        };
        self.real = Observed {
            value: Some(cfg.clone()),
            origin: Origin::Real,
        };
        self.local = Observed {
            value: Some(cfg),
            origin: Origin::Local,
        };
        self.sent = Observed::default();
    }

    pub fn clear_on_disconnect(&mut self) {
        self.connection = Connection::Disconnected;
        self.sent = Observed::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(v: u8) -> DeviceConfig {
        DeviceConfig {
            active_profile: 0,
            profiles: vec![ProfileConfig {
                index: 0,
                active_stage: 0,
                stages: vec![DpiStage {
                    enabled: true,
                    cpi: Some(v as u32 * 100),
                }],
                polling: 1,
                lighting: Lighting {
                    r: 255,
                    g: 0,
                    b: 0,
                    mode: 1,
                    speed: 8,
                    variant: 8,
                    brightness: 3,
                },
                buttons: vec![[0x81, 0, 0, 0]],
            }],
        }
    }

    #[test]
    fn origens_sao_distintas() {
        assert_ne!(Origin::Real, Origin::Confirmed);
        assert_ne!(Origin::Sent, Origin::Unknown);
        assert_ne!(Origin::Local, Origin::Simulated);
    }

    #[test]
    fn estado_real_popula_local_inicial() {
        let mut s = AppState::new();
        assert_eq!(s.real.origin, Origin::Unknown);
        s.set_real(cfg(8));
        assert_eq!(s.real.origin, Origin::Real);
        assert_eq!(s.local.origin, Origin::Local);
        assert!(!s.has_pending());
    }

    #[test]
    fn edicao_gera_pendente_sem_alterar_real() {
        let mut s = AppState::new();
        s.set_real(cfg(8));
        s.edit_local(cfg(12));
        assert!(s.has_pending());
        assert_eq!(s.real.value.as_ref().unwrap().profiles[0].stages[0].cpi, Some(800));
        assert_eq!(s.local.value.as_ref().unwrap().profiles[0].stages[0].cpi, Some(1200));
    }

    #[test]
    fn enviado_nao_e_confirmado() {
        let mut s = AppState::new();
        s.set_real(cfg(8));
        s.edit_local(cfg(12));
        s.mark_sent();
        assert_eq!(s.sent.origin, Origin::Sent);
        assert_eq!(s.confirmed.origin, Origin::Unknown);
    }

    #[test]
    fn confirmacao_sincroniza_estados() {
        let mut s = AppState::new();
        s.set_real(cfg(8));
        s.edit_local(cfg(12));
        s.mark_sent();
        s.mark_confirmed(cfg(12));
        assert_eq!(s.confirmed.origin, Origin::Confirmed);
        assert_eq!(s.sent.origin, Origin::Unknown);
        assert!(!s.has_pending());
    }

    #[test]
    fn desconexao_limpa_enviado() {
        let mut s = AppState::new();
        s.set_real(cfg(8));
        s.mark_sent();
        s.clear_on_disconnect();
        assert_eq!(s.connection, Connection::Disconnected);
        assert!(s.sent.value.is_none());
    }
}
