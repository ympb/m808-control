//! Fluxo de aplicação: validar → planejar → (se autorizado) enviar → reler → confirmar.
//!
//! Por padrão `allow_write = false`: apenas planeja e registra os pacotes.
//! Mesmo com escrita autorizada, o commit `f1` NÃO é enviado (não validado neste mouse),
//! portanto o resultado é "enviado, mas não confirmado" até releitura bem-sucedida.

use std::time::Duration;

use crate::device::DeviceManager;
use crate::error::M808Error;
use crate::persistence;
use crate::protocol::{
    commit_packet, session_packet, write_packet, ACTIVE_PROFILE, DPI_OFFSET, LED_BASE, POLLING,
    PROFILE_BASE, SIZE_2,
};
use crate::queue::{CommandQueue, Outcome, OutcomeStatus, QueuedCommand};
use crate::state::DeviceConfig;
use crate::transport::Transport;
use crate::validation::{
    dpi_encode, is_known_button_code, validate_brightness, validate_dpi, validate_polling,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeKind {
    Polling,
    DpiStage(usize),
    Lighting,
    Button(usize),
}

#[derive(Debug, Clone)]
pub struct Change {
    pub kind: ChangeKind,
    pub label: String,
    pub addr: u16,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, Default)]
pub struct ApplyPlan {
    pub changes: Vec<Change>,
}

impl ApplyPlan {
    /// Compara o estado lido com o desejado. Só produz mudanças com codificação conhecida.
    pub fn from_diff(current: &DeviceConfig, desired: &DeviceConfig) -> Result<Self, M808Error> {
        if current.active_profile != desired.active_profile {
            return Err(M808Error::FunctionNotSupported(
                "troca de perfil ativo ainda não implementada".to_string(),
            ));
        }
        let cur = current
            .profiles
            .first()
            .ok_or_else(|| M808Error::Validation("perfil atual ausente".into()))?;
        let want = desired
            .profiles
            .first()
            .ok_or_else(|| M808Error::Validation("perfil desejado ausente".into()))?;
        if cur.stages.len() != want.stages.len() {
            return Err(M808Error::Validation("número de estágios DPI divergente".into()));
        }
        if cur.buttons.len() != want.buttons.len() {
            return Err(M808Error::Validation("número de botões divergente".into()));
        }

        let base = PROFILE_BASE
            .get(want.index as usize)
            .copied()
            .ok_or_else(|| M808Error::Validation("índice de perfil inválido".into()))?;
        let mut changes = Vec::new();

        if cur.polling != want.polling {
            validate_polling(want.polling)?;
            changes.push(Change {
                kind: ChangeKind::Polling,
                label: format!("polling 0x{:02x}", want.polling),
                addr: POLLING + 2 * want.index as u16,
                data: vec![want.polling],
            });
        }

        for i in 0..want.stages.len() {
            let a = &cur.stages[i];
            let b = &want.stages[i];
            if a == b {
                continue;
            }
            let cpi = b.cpi.ok_or_else(|| {
                M808Error::Validation(format!("estágio {} sem CPI válido", i + 1))
            })?;
            validate_dpi(cpi)?;
            let (lo, hi) = dpi_encode(cpi).expect("validado acima");
            let on = if b.enabled { 1u8 } else { 0u8 };
            changes.push(Change {
                kind: ChangeKind::DpiStage(i),
                label: format!("dpi{} {} CPI", i + 1, cpi),
                addr: base + DPI_OFFSET + 6 * i as u16,
                data: vec![on, lo, hi, lo, hi],
            });
        }

        if cur.lighting != want.lighting {
            let l = &want.lighting;
            validate_brightness(l.brightness)?;
            changes.push(Change {
                kind: ChangeKind::Lighting,
                label: format!(
                    "rgb #{:02x}{:02x}{:02x} modo {:02x}",
                    l.r, l.g, l.b, l.mode
                ),
                addr: LED_BASE + 8 * want.index as u16,
                data: vec![l.r, l.g, l.b, l.mode, l.speed, l.variant, l.brightness],
            });
        }

        for (i, (a, b)) in cur.buttons.iter().zip(want.buttons.iter()).enumerate() {
            if a == b {
                continue;
            }
            if !is_known_button_code(b[0]) {
                return Err(M808Error::Validation(format!(
                    "botão {} usa código desconhecido 0x{:02x}",
                    i + 1,
                    b[0]
                )));
            }
            changes.push(Change {
                kind: ChangeKind::Button(i),
                label: format!("botão {} = {:02x}", i + 1, b[0]),
                addr: base + crate::buttons::SLOT_OFFSETS[i],
                data: b.to_vec(),
            });
        }

        Ok(Self { changes })
    }

    /// Pacotes exatos que seriam enviados — usáveis em `--dry-run`.
    pub fn packets(&self) -> Result<Vec<Vec<u8>>, M808Error> {
        self.changes
            .iter()
            .map(|c| write_packet(c.addr, &c.data))
            .collect()
    }

    fn commit_mask(&self) -> u8 {
        let mut mask = 0u8;
        for c in &self.changes {
            mask |= match c.kind {
                ChangeKind::Polling => 0x02,
                ChangeKind::DpiStage(_) => 0x10,
                ChangeKind::Lighting => 0x06, // Dragonize: LED usa 0x04 | 0x02
                ChangeKind::Button(_) => 0x04,
            };
        }
        mask
    }
}

/// Troca o perfil ativo (`0x2c`) com commit `0x01` e verifica por releitura.
pub fn apply_active_profile<T: Transport>(
    transport: &mut T,
    index: u8,
    delay_ms: u64,
) -> Result<ApplyReport, M808Error> {
    if index as usize >= PROFILE_BASE.len() {
        return Err(M808Error::Validation("perfil deve ser 0..4".into()));
    }
    let outcomes = {
        let mut queue = CommandQueue::new(transport);
        queue.min_interval = Duration::from_millis(delay_ms.max(8));
        queue.enqueue(QueuedCommand::set(
            "abrir sessão",
            session_packet(true),
            SIZE_2,
        ));
        queue.enqueue(QueuedCommand::set(
            &format!("perfil ativo {}", index + 1),
            write_packet(ACTIVE_PROFILE, &[index, 0])?,
            SIZE_2,
        ));
        queue.enqueue(QueuedCommand::set("commit perfil", commit_packet(0x01), SIZE_2));
        queue.enqueue(QueuedCommand::set(
            "fechar sessão",
            session_packet(false),
            SIZE_2,
        ));
        queue.run_all().to_vec()
    };
    let all_sent = outcomes.iter().all(|o| o.status == OutcomeStatus::Sent);
    let mut report = ApplyReport {
        dry_run: false,
        outcomes,
        confirmed: false,
        verified: None,
        message: String::new(),
        commit_mask: 0x01,
        needs_reconnect: true,
    };
    if !all_sent {
        report.message = "Falha ao trocar perfil.".into();
        return Ok(report);
    }
    let mut manager = DeviceManager::new(transport);
    manager.delay_ms = delay_ms;
    match manager.read_config() {
        Ok(cfg) => {
            report.confirmed = cfg.active_profile == index;
            report.message = if report.confirmed {
                format!("Perfil {} ativo e confirmado por releitura.", index + 1)
            } else {
                "Perfil enviado, mas a releitura não confirmou.".into()
            };
            report.verified = Some(cfg);
        }
        Err(e) => report.message = format!("Perfil enviado, mas a releitura falhou: {}", e),
    }
    Ok(report)
}

/// Aplica os slots de macro alterados, com commit `0x08` e verificação por releitura.
pub fn apply_macros<T: Transport>(
    transport: &mut T,
    before: &[[u8; crate::macros::SLOT_LEN]],
    after: &[[u8; crate::macros::SLOT_LEN]],
    allow_write: bool,
    make_backup: bool,
    delay_ms: u64,
) -> Result<ApplyReport, M808Error> {
    if before.len() != crate::macros::SLOTS || after.len() != crate::macros::SLOTS {
        return Err(M808Error::Validation("esperados 15 slots de macro".into()));
    }
    let changed: Vec<usize> = (0..crate::macros::SLOTS)
        .filter(|&i| before[i] != after[i])
        .collect();

    if changed.is_empty() {
        return Ok(ApplyReport {
            dry_run: !allow_write,
            outcomes: Vec::new(),
            confirmed: true,
            verified: None,
            message: "Nenhuma macro alterada.".into(),
            commit_mask: 0,
            needs_reconnect: false,
        });
    }

    if !allow_write {
        let outcomes = changed
            .iter()
            .map(|i| Outcome {
                label: format!("PLANEJADO: macro {}", i + 1),
                status: OutcomeStatus::Planned,
                attempts: 0,
                elapsed_ms: 0,
                detail: Some(format!("endereço 0x{:04x}", crate::macros::BASE + 200 * *i as u16)),
            })
            .collect();
        return Ok(ApplyReport {
            dry_run: true,
            outcomes,
            confirmed: false,
            verified: None,
            message: format!("{} macro(s) planejada(s), nada enviado.", changed.len()),
            commit_mask: 0x08,
            needs_reconnect: false,
        });
    }

    if make_backup {
        persistence::backup_macros(before)?;
    }

    let outcomes = {
        let mut queue = CommandQueue::new(transport);
        queue.min_interval = Duration::from_millis(delay_ms.max(8));
        queue.enqueue(QueuedCommand::set(
            "abrir sessão",
            session_packet(true),
            SIZE_2,
        ));
        for &i in &changed {
            // Cada chunk vai para um endereço diferente: se todos forem
            // escritos no mesmo endereço, o último (geralmente zeros) apaga
            // os eventos gravados no início do slot.
            let mut addr = crate::macros::BASE + (crate::macros::SLOT_LEN * i) as u16;
            for chunk in after[i].chunks(56) {
                queue.enqueue(QueuedCommand::set(
                    &format!("macro {} @0x{:04x}", i + 1, addr),
                    write_packet(addr, chunk)?,
                    if chunk.len() <= 8 { SIZE_2 } else { 64 },
                ));
                addr = addr.wrapping_add(chunk.len() as u16);
            }
        }
        queue.enqueue(QueuedCommand::set("commit macros", commit_packet(0x08), SIZE_2));
        queue.enqueue(QueuedCommand::set(
            "fechar sessão",
            session_packet(false),
            SIZE_2,
        ));
        queue.run_all().to_vec()
    };

    let all_sent = outcomes.iter().all(|o| o.status == OutcomeStatus::Sent);
    let mut report = ApplyReport {
        dry_run: false,
        outcomes,
        confirmed: false,
        verified: None,
        message: String::new(),
        commit_mask: 0x08,
        // O firmware adota macros novas após reenumeração, como o Dragonize faz.
        needs_reconnect: true,
    };
    if !all_sent {
        report.message = "Falha ao enviar macros. Estado não confirmado.".into();
        return Ok(report);
    }

    let mut manager = DeviceManager::new(transport);
    manager.delay_ms = delay_ms;
    match manager.read_macros() {
        Ok(lidos) => {
            report.confirmed = changed.iter().all(|&i| lidos[i] == after[i]);
            report.message = if report.confirmed {
                "Macros enviadas e confirmadas por releitura.".into()
            } else {
                "Macros enviadas, mas a releitura divergiu.".into()
            };
        }
        Err(e) => report.message = format!("Macros enviadas, mas não foi possível reler: {}", e),
    }
    Ok(report)
}

/// Confirma apenas os campos que foram enviados — não exige igualdade integral
/// (o dispositivo lê 5 estágios, mesmo quando o plano só alterou um).
fn verify_matches(verified: &DeviceConfig, desired: &DeviceConfig, plan: &ApplyPlan) -> bool {
    if verified.active_profile != desired.active_profile {
        return false;
    }
    let (Some(v), Some(w)) = (verified.profiles.first(), desired.profiles.first()) else {
        return false;
    };
    for c in &plan.changes {
        let ok = match c.kind {
            ChangeKind::Polling => v.polling == w.polling,
            ChangeKind::DpiStage(i) => v.stages.get(i) == w.stages.get(i),
            ChangeKind::Lighting => v.lighting == w.lighting,
            ChangeKind::Button(i) => v.buttons.get(i) == w.buttons.get(i),
        };
        if !ok {
            return false;
        }
    }
    true
}

#[derive(Debug)]
pub struct ApplyReport {
    pub dry_run: bool,
    pub outcomes: Vec<Outcome>,
    pub confirmed: bool,
    pub verified: Option<DeviceConfig>,
    pub message: String,
    pub commit_mask: u8,
    /// DPI/polling exigem reenumeração para o sensor adotar o novo valor.
    pub needs_reconnect: bool,
}

/// Aplica o plano. Com `allow_write = false`, nada é enviado.
pub fn apply_plan<T: Transport>(
    transport: &mut T,
    plan: &ApplyPlan,
    current: &DeviceConfig,
    desired: &DeviceConfig,
    allow_write: bool,
    make_backup: bool,
    delay_ms: u64,
) -> Result<ApplyReport, M808Error> {
    let commit_mask = plan.commit_mask();

    if plan.changes.is_empty() {
        return Ok(ApplyReport {
            dry_run: !allow_write,
            outcomes: Vec::new(),
            confirmed: true,
            verified: None,
            message: "Nenhuma alteração pendente.".to_string(),
            commit_mask,
            needs_reconnect: false,
        });
    }

    if !allow_write {
        let outcomes = plan
            .changes
            .iter()
            .map(|c| Outcome {
                label: format!("PLANEJADO: {}", c.label),
                status: OutcomeStatus::Planned,
                attempts: 0,
                elapsed_ms: 0,
                detail: Some(format!("endereço 0x{:04x}", c.addr)),
            })
            .collect();
        return Ok(ApplyReport {
            dry_run: true,
            outcomes,
            confirmed: false,
            verified: None,
            message: format!(
                "Nada foi enviado. {} pacote(s) planejado(s). Use allow_write após autorização e backup.",
                plan.changes.len()
            ),
            commit_mask,
            needs_reconnect: plan
                .changes
                .iter()
                .any(|c| matches!(c.kind, ChangeKind::DpiStage(_) | ChangeKind::Polling)),
        });
    }

    if make_backup {
        persistence::backup_config(current)?;
    }

    let packets = plan.packets()?;
    let outcomes = {
        let mut queue = CommandQueue::new(transport);
        queue.min_interval = Duration::from_millis(delay_ms.max(8));
        queue.enqueue(QueuedCommand::set(
            "abrir sessão",
            session_packet(true),
            SIZE_2,
        ));
        for (i, packet) in packets.iter().enumerate() {
            let size = packet.len();
            queue.enqueue(QueuedCommand::set(
                &format!("escrita {}", i + 1),
                packet.clone(),
                size,
            ));
        }
        // Commit por bit, na ordem usada pelo Dragonize/RDCfg.
        for bit in [0x02u8, 0x10, 0x01, 0x04, 0x08] {
            if commit_mask & bit != 0 {
                queue.enqueue(QueuedCommand::set(
                    &format!("commit 0x{:02x}", bit),
                    commit_packet(bit),
                    SIZE_2,
                ));
            }
        }
        queue.enqueue(QueuedCommand::set(
            "fechar sessão",
            session_packet(false),
            SIZE_2,
        ));
        queue.run_all().to_vec()
    };

    let all_sent = outcomes
        .iter()
        .all(|o| o.status == OutcomeStatus::Sent);

    let mut report = ApplyReport {
        dry_run: false,
        outcomes,
        confirmed: false,
        verified: None,
        message: String::new(),
        commit_mask,
        needs_reconnect: plan
            .changes
            .iter()
            .any(|c| matches!(c.kind, ChangeKind::DpiStage(_) | ChangeKind::Polling)),
    };

    if !all_sent {
        report.message = "Falha ao enviar um ou mais comandos. Estado não confirmado.".to_string();
        return Ok(report);
    }

    let mut manager = DeviceManager::new(transport);
    manager.delay_ms = delay_ms;
    match manager.read_config() {
        Ok(verified) => {
            report.confirmed = verify_matches(&verified, desired, plan);
            report.message = if report.confirmed {
                "Comandos enviados e confirmados por releitura.".to_string()
            } else {
                "Comandos enviados, mas a releitura não confirmou o estado desejado.".to_string()
            };
            report.verified = Some(verified);
        }
        Err(e) => {
            report.message = format!(
                "Comandos enviados, mas não foi possível reler para confirmar: {}",
                e
            );
        }
    }
    report.message.push_str(" Se o polling mudou, reconecte o mouse para o novo intervalo ser adotado.");
    Ok(report)
}

/// Pacote de commit para um plano (exposto para inspeção/dry-run).
pub fn commit_packet_for(plan: &ApplyPlan) -> Vec<u8> {
    commit_packet(plan.commit_mask())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::MockTransport;
    use crate::state::{DpiStage, Lighting, ProfileConfig};
    use crate::validation::Polling;

    fn cfg(polling: u8, cpi: u32, color: u8) -> DeviceConfig {
        DeviceConfig {
            active_profile: 0,
            profiles: vec![ProfileConfig {
                index: 0,
                active_stage: 0,
                stages: vec![DpiStage {
                    enabled: true,
                    cpi: Some(cpi),
                }],
                polling,
                lighting: Lighting {
                    r: color,
                    g: 0,
                    b: 0,
                    mode: 1,
                    speed: 8,
                    variant: 8,
                    brightness: 3,
                },
                buttons: vec![[0x81, 0, 0, 0], [0x82, 0, 0, 0]],
            }],
        }
    }

    fn reply(addr: u16, data: &[u8]) -> Vec<u8> {
        let mut b = vec![
            0x02,
            0x08,
            addr as u8 & 0xfe,
            0x60 + (addr >> 8) as u8,
            data.len() as u8,
            0,
            0xfa,
            0xfa,
        ];
        b.extend_from_slice(data);
        b.resize(64, 0);
        b
    }

    #[test]
    fn plano_detecta_mudancas_e_valida() {
        let current = cfg(1, 800, 255);
        let desired = cfg(Polling::Hz500.as_byte(), 1200, 0);
        let plan = ApplyPlan::from_diff(&current, &desired).unwrap();
        assert_eq!(plan.changes.len(), 3);
        assert!(plan.packets().unwrap().len() == 3);
        assert_ne!(plan.commit_mask(), 0);
    }

    #[test]
    fn plano_rejeita_cpi_invalido() {
        let current = cfg(1, 800, 255);
        let desired = cfg(1, 1234, 255);
        assert!(ApplyPlan::from_diff(&current, &desired).is_err());
    }

    #[test]
    fn dry_run_nao_envia_nada() {
        let current = cfg(1, 800, 255);
        let desired = cfg(2, 1200, 255);
        let plan = ApplyPlan::from_diff(&current, &desired).unwrap();
        let mut t = MockTransport::default();
        let report = apply_plan(&mut t, &plan, &current, &desired, false, false, 0).unwrap();
        assert!(report.dry_run);
        assert!(!report.confirmed);
        assert!(t.sent_packets().is_empty());
        assert!(report.outcomes.iter().all(|o| o.status == OutcomeStatus::Planned));
    }

    #[test]
    fn sem_mudancas_nao_envia_nada() {
        let current = cfg(1, 800, 255);
        let plan = ApplyPlan::from_diff(&current, &current).unwrap();
        assert!(plan.changes.is_empty());
        let mut t = MockTransport::default();
        let report = apply_plan(&mut t, &plan, &current, &current, true, false, 0).unwrap();
        assert!(t.sent_packets().is_empty());
        assert!(report.message.contains("Nenhuma alteração"));
    }

    #[test]
    fn ativa_perfil_e_confirma() {
        let dpi = [0x01u8, 0x12, 0, 0x12, 0, 0];
        let light = [255u8, 0, 0, 1, 8, 8, 3];
        let buttons = [0x81u8, 0, 0, 0];
        let mut t = MockTransport::with_replies(vec![
            reply(ACTIVE_PROFILE, &[2]),
            reply(PROFILE_BASE[2] + 2, &[0]),
            reply(PROFILE_BASE[2] + DPI_OFFSET, &dpi),
            reply(POLLING + 4, &[1]),
            reply(LED_BASE + 16, &light),
            // 10 botões nos endereços do modelo (8 + roda)
            reply(PROFILE_BASE[2] + 0x42, &buttons),
            reply(PROFILE_BASE[2] + 0x46, &[0; 4]),
            reply(PROFILE_BASE[2] + 0x4a, &[0; 4]),
            reply(PROFILE_BASE[2] + 0x4e, &[0; 4]),
            reply(PROFILE_BASE[2] + 0x52, &[0; 4]),
            reply(PROFILE_BASE[2] + 0x56, &[0; 4]),
            reply(PROFILE_BASE[2] + 0x5a, &[0; 4]),
            reply(PROFILE_BASE[2] + 0x5e, &[0; 4]),
            reply(PROFILE_BASE[2] + 0x9a, &[0; 4]),
            reply(PROFILE_BASE[2] + 0x9e, &[0; 4]),
        ]);
        let report = apply_active_profile(&mut t, 2, 0).unwrap();
        assert!(report.confirmed);
        assert!(t.count_prefix(&[0x02, 0xf1]) >= 1);
    }

    #[test]
    fn macros_dry_run_nao_envia() {
        use crate::macros::{self, Event};
        let before = vec![[0u8; macros::SLOT_LEN]; macros::SLOTS];
        let mut after = before.clone();
        after[0] = macros::encode(&[Event::MouseDown(0x01)]).unwrap();
        let mut t = MockTransport::default();
        let report =
            apply_macros(&mut t, &before, &after, false, false, 0).unwrap();
        assert!(report.dry_run);
        assert!(t.sent_packets().is_empty());
        assert_eq!(report.commit_mask, 0x08);
    }

    #[test]
    fn chunks_de_macro_vão_para_endereços_diferentes() {
        use crate::macros::{self, Event};
        let before = vec![[0u8; macros::SLOT_LEN]; macros::SLOTS];
        let mut after = before.clone();
        after[0] = macros::encode(&[
            Event::KeyDown(0x04),
            Event::Delay(100),
            Event::KeyUp(0x04),
        ])
        .unwrap();

        let mut t = MockTransport::default();
        let _ = apply_macros(&mut t, &before, &after, true, false, 0).unwrap();

        let enderecos: Vec<u16> = t
            .sent_packets()
            .iter()
            .filter(|p| p.len() > 4 && p[1] == 0xf3)
            .map(|p| u16::from_le_bytes([p[2], p[3]]))
            .collect();
        assert_eq!(
            enderecos,
            vec![
                macros::BASE,
                macros::BASE + 56,
                macros::BASE + 112,
                macros::BASE + 168,
            ]
        );
    }

    #[test]
    fn macros_aplicadas_e_confirmadas() {
        use crate::macros;
        let before = vec![[0u8; macros::SLOT_LEN]; macros::SLOTS];
        let mut after = before.clone();
        after[0][0] = 0x81;
        after[0][1] = 0x01;

        let mut replies = Vec::new();
        let mut addr = macros::BASE;
        for _ in 0..macros::SLOTS {
            let mut offset = 0usize;
            while offset < macros::SLOT_LEN {
                let k = (macros::SLOT_LEN - offset).min(56);
                let mut data = vec![0u8; k];
                if addr == macros::BASE && offset == 0 {
                    data[0] = 0x81;
                    data[1] = 0x01;
                }
                replies.push(reply(addr, &data));
                addr = addr.wrapping_add(k as u16);
                offset += k;
            }
        }
        let mut t = MockTransport::with_replies(replies);
        let report = apply_macros(&mut t, &before, &after, true, false, 0).unwrap();
        assert!(report.confirmed);
        assert!(t.count_prefix(&[0x02, 0xf1]) >= 1);
        assert!(t.count_prefix(&[0x03, 0xf3]) >= 4);
    }

    #[test]
    fn aplicacao_com_mock_confirma_por_releitura() {
        let current = cfg(1, 800, 255);
        let desired = cfg(2, 1200, 0);
        let plan = ApplyPlan::from_diff(&current, &desired).unwrap();

        let dpi = [
            0x01, 0x1b, 0x00, 0x1b, 0x00, 0x00, 0x00, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        let light = [0, 0, 0, 1, 8, 8, 3];
        let buttons = [0x81u8, 0, 0, 0, 0x82, 0, 0, 0];
        let mut t = MockTransport::with_replies(vec![
            reply(0x2c, &[0]),
            reply(0x42, &[0]),
            reply(0x44, &dpi),
            reply(POLLING, &[2]),
            reply(LED_BASE, &light),
            reply(PROFILE_BASE[0] + 0x42, &buttons),
            reply(PROFILE_BASE[0] + 0x46, &[0; 4]),
            reply(PROFILE_BASE[0] + 0x4a, &[0; 4]),
            reply(PROFILE_BASE[0] + 0x4e, &[0; 4]),
            reply(PROFILE_BASE[0] + 0x52, &[0; 4]),
            reply(PROFILE_BASE[0] + 0x56, &[0; 4]),
            reply(PROFILE_BASE[0] + 0x5a, &[0; 4]),
            reply(PROFILE_BASE[0] + 0x5e, &[0; 4]),
            reply(PROFILE_BASE[0] + 0x9a, &[0; 4]),
            reply(PROFILE_BASE[0] + 0x9e, &[0; 4]),
        ]);
        let report = apply_plan(&mut t, &plan, &current, &desired, true, false, 0).unwrap();
        assert!(report.outcomes.iter().all(|o| o.status == OutcomeStatus::Sent));
        assert!(report.confirmed);
        assert!(report.message.contains("confirmados"));
        assert!(t.count_prefix(&[0x02, 0xf1]) >= 2);
        assert!(report.needs_reconnect);
        assert!(report.message.contains("confirmados"));
        assert_eq!(t.count_prefix(&[0x02, 0xf3]), 3);
    }
}
