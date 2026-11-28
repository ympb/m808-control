//! Persistência local em `~/.config/m808-control/` com schema versionado e backup.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::error::M808Error;
use crate::state::DeviceConfig;

pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Serialize, Deserialize)]
struct Envelope<T> {
    schema_version: u32,
    saved_at_unix: u64,
    data: T,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn config_dir() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("m808-control");
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".config").join("m808-control")
}

fn ensure_dirs(dir: &Path) -> Result<(), M808Error> {
    for sub in ["profiles", "backups", "logs"] {
        std::fs::create_dir_all(dir.join(sub))
            .map_err(|e| M808Error::Persistence(e.to_string()))?;
    }
    Ok(())
}

fn safe_name(name: &str) -> Result<&str, M808Error> {
    if name.is_empty()
        || name.len() > 64
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(M808Error::Validation(
            "nome deve ter até 64 caracteres alfanuméricos, '-' ou '_'".to_string(),
        ));
    }
    Ok(name)
}

fn save_json<T: Serialize>(dir: &Path, sub: &str, name: &str, data: &T) -> Result<PathBuf, M808Error> {
    ensure_dirs(dir)?;
    let name = safe_name(name)?;
    let envelope = Envelope {
        schema_version: SCHEMA_VERSION,
        saved_at_unix: now(),
        data,
    };
    let text = serde_json::to_string_pretty(&envelope)
        .map_err(|e| M808Error::Persistence(e.to_string()))?;
    let path = dir.join(sub).join(format!("{}.json", name));
    std::fs::write(&path, text).map_err(|e| M808Error::Persistence(e.to_string()))?;
    Ok(path)
}

fn load_json<T: for<'de> Deserialize<'de>>(dir: &Path, sub: &str, name: &str) -> Result<T, M808Error> {
    let name = safe_name(name)?;
    let path = dir.join(sub).join(format!("{}.json", name));
    let text = std::fs::read_to_string(&path).map_err(|_| M808Error::Persistence("arquivo não encontrado".into()))?;
    let envelope: Envelope<T> = serde_json::from_str(&text)
        .map_err(|e| M808Error::Persistence(format!("JSON inválido: {}", e)))?;
    if envelope.schema_version != SCHEMA_VERSION {
        return Err(M808Error::Persistence(format!(
            "schema {} não suportado (esperado {})",
            envelope.schema_version, SCHEMA_VERSION
        )));
    }
    Ok(envelope.data)
}

pub fn save_profile(name: &str, cfg: &DeviceConfig) -> Result<PathBuf, M808Error> {
    save_json(&config_dir(), "profiles", name, cfg)
}

pub fn load_profile(name: &str) -> Result<DeviceConfig, M808Error> {
    load_json(&config_dir(), "profiles", name)
}

/// Snapshot único: um só arquivo, sobrescrito a cada operação.
/// Guarda config e macros juntos; o campo ausente é preservado de `latest.json`.
#[derive(Debug, Serialize, Deserialize)]
pub struct Snapshot {
    pub schema_version: u32,
    pub saved_at_unix: u64,
    pub config: Option<DeviceConfig>,
    /// Cada slot virado Vec<u8> porque serde não serializa arrays de 200 bytes.
    pub macros: Option<Vec<Vec<u8>>>,
}

fn write_snapshot(snap: Snapshot) -> Result<PathBuf, M808Error> {
    write_snapshot_in(&config_dir(), snap)
}

fn write_snapshot_in(dir: &Path, mut snap: Snapshot) -> Result<PathBuf, M808Error> {
    ensure_dirs(dir)?;
    let path = dir.join("backups").join("latest.json");
    if let Ok(text) = std::fs::read_to_string(&path) {
        if let Ok(anterior) = serde_json::from_str::<Snapshot>(&text) {
            if snap.config.is_none() {
                snap.config = anterior.config;
            }
            if snap.macros.is_none() {
                snap.macros = anterior.macros;
            }
        }
    }
    snap.schema_version = SCHEMA_VERSION;
    snap.saved_at_unix = now();
    let tmp = path.with_extension("json.tmp");
    let texto = serde_json::to_string_pretty(&snap)
        .map_err(|e| M808Error::Persistence(e.to_string()))?;
    std::fs::write(&tmp, texto).map_err(|e| M808Error::Persistence(e.to_string()))?;
    std::fs::rename(&tmp, &path).map_err(|e| M808Error::Persistence(e.to_string()))?;
    Ok(path)
}

/// Sobrescreve o snapshot com a configuração atual lida do mouse.
pub fn backup_config(cfg: &DeviceConfig) -> Result<PathBuf, M808Error> {
    write_snapshot(Snapshot {
        schema_version: SCHEMA_VERSION,
        saved_at_unix: 0,
        config: Some(cfg.clone()),
        macros: None,
    })
}

/// Sobrescreve o snapshot com os slots de macro atuais lidos do mouse.
pub fn backup_macros(slots: &[[u8; crate::macros::SLOT_LEN]]) -> Result<PathBuf, M808Error> {
    write_snapshot(Snapshot {
        schema_version: SCHEMA_VERSION,
        saved_at_unix: 0,
        config: None,
        macros: Some(slots.iter().map(|s| s.to_vec()).collect()),
    })
}

/// Compatibilidade: backup genérico (não usado pelo fluxo atual).
pub fn backup<T: Serialize>(label: &str, data: &T) -> Result<PathBuf, M808Error> {
    save_json(&config_dir(), "backups", label, data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{Lighting, ProfileConfig};

    fn sample() -> DeviceConfig {
        DeviceConfig {
            active_profile: 0,
            profiles: vec![ProfileConfig {
                index: 0,
                active_stage: 0,
                stages: Vec::new(),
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
                buttons: Vec::new(),
            }],
        }
    }

    #[test]
    fn salva_e_carrega_perfil() {
        let dir = std::env::temp_dir().join(format!("m808-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        save_json(&dir, "profiles", "gaming", &sample()).unwrap();
        let loaded: DeviceConfig = load_json(&dir, "profiles", "gaming").unwrap();
        assert_eq!(loaded, sample());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejeita_nome_inseguro() {
        let dir = std::env::temp_dir();
        assert!(save_json(&dir, "profiles", "../ruim", &sample()).is_err());
        assert!(save_json(&dir, "profiles", "", &sample()).is_err());
    }

    #[test]
    fn backup_unico_preserva_config_e_macros() {
        let dir = std::env::temp_dir().join(format!("m808-snapshot-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        write_snapshot_in(
            &dir,
            Snapshot {
                schema_version: 1,
                saved_at_unix: 0,
                config: Some(sample()),
                macros: None,
            },
        )
        .unwrap();
        write_snapshot_in(
            &dir,
            Snapshot {
                schema_version: 1,
                saved_at_unix: 0,
                config: None,
                macros: Some(vec![vec![0x81, 0, 0, 0]]),
            },
        )
        .unwrap();
        let arquivos: Vec<_> = std::fs::read_dir(dir.join("backups"))
            .unwrap()
            .flatten()
            .collect();
        assert_eq!(arquivos.len(), 1);
        let texto = std::fs::read_to_string(dir.join("backups/latest.json")).unwrap();
        let snap: Snapshot = serde_json::from_str(&texto).unwrap();
        assert!(snap.config.is_some());
        assert!(snap.macros.is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn backup_e_versionado() {
        let dir = std::env::temp_dir().join(format!("m808-backup-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let p = save_json(&dir, "backups", "pre-f2-1", &sample()).unwrap();
        let text = std::fs::read_to_string(p).unwrap();
        assert!(text.contains("\"schema_version\": 1"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
