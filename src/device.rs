//! Gerenciador de dispositivo: leitura de configuração via protocolo validado.
//! Neste módulo NÃO há escrita de configuração (f3/f1).

use std::time::Duration;

use crate::error::M808Error;
use crate::protocol::{
    choose_report, read_packet, session_packet, validate_reply, ACTIVE_PROFILE, DPI_OFFSET,
    LED_BASE, POLLING, PROFILE_BASE, SIZE_2,
};
use crate::state::{DeviceConfig, DpiStage, Lighting, ProfileConfig};
use crate::transport::Transport;
use crate::validation::dpi_decode;

pub struct DeviceManager<T: Transport> {
    pub transport: T,
    /// Atraso após cada SET_REPORT de leitura; 4 ms em produção, 0 nos testes.
    pub delay_ms: u64,
}

impl<T: Transport> DeviceManager<T> {
    pub fn new(transport: T) -> Self {
        Self {
            transport,
            delay_ms: 4,
        }
    }

    /// Leitura f2 de `n` bytes, quebrada em blocos de até 56 bytes.
    pub fn read_bytes(&mut self, addr: u16, n: usize) -> Result<Vec<u8>, M808Error> {
        let mut out = Vec::with_capacity(n);
        let (mut current, mut left) = (addr, n);
        while left > 0 {
            let k = left.min(56);
            let (id, size) = choose_report(k);
            let packet = read_packet(id, current, k)?;
            self.transport.set_feature(&packet, size)?;
            if self.delay_ms > 0 {
                std::thread::sleep(Duration::from_millis(self.delay_ms));
            }
            let reply = self.transport.get_feature(id, size)?;
            validate_reply(&reply, current)?;
            out.extend_from_slice(&reply[8..8 + k]);
            current = current.wrapping_add(k as u16);
            left -= k;
        }
        Ok(out)
    }

    fn read_field(&mut self, addr: u16, n: usize) -> Result<Vec<u8>, M808Error> {
        self.read_bytes(addr, n)
    }

    /// Lê os 5 perfis onboard completos (cada um com DPI/polling/RGB/botões).
    pub fn read_profiles(&mut self) -> Result<Vec<ProfileConfig>, M808Error> {
        self.transport
            .set_feature(&session_packet(true), SIZE_2)?;
        let result = (|| {
            let mut out = Vec::with_capacity(PROFILE_BASE.len());
            for (p, &base) in PROFILE_BASE.iter().enumerate() {
                let stage = self.read_field(base + 2, 1)?[0];
                let raw = self.read_field(base + DPI_OFFSET, 30)?;
                let stages = (0..5)
                    .map(|i| {
                        let s = &raw[i * 6..i * 6 + 5];
                        DpiStage {
                            enabled: s[0] != 0,
                            cpi: dpi_decode(s[1], s[2]),
                        }
                    })
                    .collect();
                let polling = self.read_field(POLLING + 2 * p as u16, 1)?[0];
                let led = self.read_field(LED_BASE + 8 * p as u16, 7)?;
                let buttons = self.read_buttons(base)?;
                out.push(ProfileConfig {
                    index: p as u8,
                    active_stage: stage,
                    stages,
                    polling,
                    lighting: Lighting {
                        r: led[0],
                        g: led[1],
                        b: led[2],
                        mode: led[3],
                        speed: led[4],
                        variant: led[5],
                        brightness: led[6],
                    },
                    buttons,
                });
            }
            Ok(out)
        })();
        let _ = self.transport.set_feature(&session_packet(false), SIZE_2);
        result
    }

    /// Lê os 15 slots de macro onboard (200 bytes cada).
    pub fn read_macros(&mut self) -> Result<Vec<[u8; crate::macros::SLOT_LEN]>, M808Error> {
        self.transport
            .set_feature(&session_packet(true), SIZE_2)?;
        let result = (|| {
            let mut slots = Vec::with_capacity(crate::macros::SLOTS);
            for s in 0..crate::macros::SLOTS {
                let addr = crate::macros::BASE + (crate::macros::SLOT_LEN * s) as u16;
                let bytes = self.read_bytes(addr, crate::macros::SLOT_LEN)?;
                let mut arr = [0u8; crate::macros::SLOT_LEN];
                arr.copy_from_slice(&bytes[..crate::macros::SLOT_LEN]);
                slots.push(arr);
            }
            Ok(slots)
        })();
        let _ = self.transport.set_feature(&session_packet(false), SIZE_2);
        result
    }

    /// Lê os botões nos endereços do modelo M808 (8 botões + roda up/down).
    fn read_buttons(&mut self, base: u16) -> Result<Vec<[u8; 4]>, M808Error> {
        let mut out = Vec::with_capacity(crate::buttons::SLOT_OFFSETS.len());
        for off in crate::buttons::SLOT_OFFSETS {
            let b = self.read_field(base + off, 4)?;
            out.push([b[0], b[1], b[2], b[3]]);
        }
        Ok(out)
    }

    /// Lê o perfil ativo e seus campos. A sessão sempre é fechada, mesmo em erro.
    pub fn read_config(&mut self) -> Result<DeviceConfig, M808Error> {
        self.transport
            .set_feature(&session_packet(true), SIZE_2)?;

        let result = (|| {
            let active = self.read_field(ACTIVE_PROFILE, 1)?[0];
            let idx = if (active as usize) < PROFILE_BASE.len() {
                active as usize
            } else {
                0
            };
            let base = PROFILE_BASE[idx];

            let stage = self.read_field(base + 2, 1)?[0];
            let raw_dpi = self.read_field(base + DPI_OFFSET, 30)?;
            let mut stages = Vec::new();
            for i in 0..5 {
                let s = &raw_dpi[i * 6..i * 6 + 5];
                stages.push(DpiStage {
                    enabled: s[0] != 0,
                    cpi: dpi_decode(s[1], s[2]),
                });
            }

            let polling = self.read_field(POLLING + 2 * idx as u16, 1)?[0];
            let led = self.read_field(LED_BASE + 8 * idx as u16, 7)?;
            let buttons = self.read_buttons(base)?;

            let lighting = Lighting {
                r: led[0],
                g: led[1],
                b: led[2],
                mode: led[3],
                speed: led[4],
                variant: led[5],
                brightness: led[6],
            };

            Ok(DeviceConfig {
                active_profile: active,
                profiles: vec![ProfileConfig {
                    index: idx as u8,
                    active_stage: stage,
                    stages,
                    polling,
                    lighting,
                    buttons,
                }],
            })
        })();

        // Fechar sessão mesmo se a leitura falhar.
        let _ = self.transport.set_feature(&session_packet(false), SIZE_2);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::MockTransport;

    fn reply(addr: u16, data: &[u8]) -> Vec<u8> {
        let mut b = vec![0x02, 0x08, addr as u8 & 0xfe, 0x60 + (addr >> 8) as u8, data.len() as u8, 0, 0xfa, 0xfa];
        b.extend_from_slice(data);
        b.resize(64, 0);
        b
    }

    fn mock_with_observed_values() -> MockTransport {
        let dpi = [
            0x01, 0x1b, 0x00, 0x1b, 0x00, 0x00, 0x01, 0x12, 0x00, 0x12, 0x00, 0x00, 0x01,
            0x1f, 0x00, 0x1f, 0x00, 0x00, 0x01, 0x24, 0x00, 0x24, 0x00, 0x00, 0x01, 0x12,
            0x00, 0x12, 0x00, 0x00,
        ];
        let light = [0xff, 0x00, 0x00, 0x01, 0x08, 0x08, 0x03];
        let botoes: [[u8; 4]; 10] = [
            [0x81, 0, 0, 0],
            [0x82, 0xff, 0, 0],
            [0x01, 4, 4, 2],
            [0x85, 0, 0, 0],
            [0x84, 0, 0, 0],
            [0x8a, 0, 0, 0],
            [0x89, 0, 0, 0],
            [0x9b, 4, 0, 0],
            [0x8d, 0, 0, 0],
            [0x8b, 0, 0, 0],
        ];
        let mut replies = vec![
            reply(ACTIVE_PROFILE, &[0x00]),
            reply(PROFILE_BASE[0] + 2, &[0x00]),
            reply(PROFILE_BASE[0] + DPI_OFFSET, &dpi),
            reply(POLLING, &[0x01]),
            reply(LED_BASE, &light),
        ];
        for (off, b) in crate::buttons::SLOT_OFFSETS.iter().zip(botoes.iter()) {
            replies.push(reply(PROFILE_BASE[0] + off, b));
        }
        MockTransport::with_replies(replies)
    }

    #[test]
    fn le_configuracao_observada_e_fecha_sessao() {
        let mut mgr = DeviceManager::new(mock_with_observed_values());
        mgr.delay_ms = 0;
        let cfg = mgr.read_config().unwrap();
        assert_eq!(cfg.active_profile, 0);
        let p = &cfg.profiles[0];
        assert_eq!(p.active_stage, 0);
        assert_eq!(p.polling, 1);
        assert_eq!(p.stages[0].cpi, Some(1200));
        assert_eq!(p.stages[1].cpi, Some(800));
        assert_eq!(p.lighting.r, 255);
        assert_eq!(p.lighting.brightness, 3);
        assert_eq!(p.buttons[0], [0x81, 0, 0, 0]);
        let sent = mgr.transport.sent_packets();
        assert_eq!(&sent[0][..3], &[0x02, 0xf5, 0x00]);
        assert_eq!(&sent[sent.len() - 1][..3], &[0x02, 0xf5, 0x01]);
        assert_eq!(mgr.transport.count_prefix(&[0x02, 0xf2]), 14);
        assert_eq!(mgr.transport.count_prefix(&[0x03, 0xf2]), 1);
    }

    #[test]
    fn le_cinco_perfis() {
        let mut replies = Vec::new();
        for (p, &base) in PROFILE_BASE.iter().enumerate() {
            replies.push(reply(base + 2, &[0]));
            replies.push(reply(base + DPI_OFFSET, &[1, 0x12, 0, 0x12, 0, 0]));
            replies.push(reply(POLLING + 2 * p as u16, &[1]));
            replies.push(reply(LED_BASE + 8 * p as u16, &[255, 0, 0, 1, 8, 8, 3]));
            for off in crate::buttons::SLOT_OFFSETS {
                replies.push(reply(base + off, &[0x81u8, 0, 0, 0]));
            }
        }
        let t = MockTransport::with_replies(replies);
        let mut mgr = DeviceManager::new(t);
        mgr.delay_ms = 0;
        let perfis = mgr.read_profiles().unwrap();
        assert_eq!(perfis.len(), 5);
        assert_eq!(perfis[0].polling, 1);
        assert_eq!(perfis[4].stages[0].cpi, Some(800));
    }

    #[test]
    fn le_macros_da_memoria() {
        use crate::macros::{self, Event};

        let events = vec![Event::MouseDown(0x01), Event::Delay(100)];
        let slot0 = macros::encode(&events).unwrap();
        let mut replies = Vec::new();
        let mut addr = macros::BASE;
        for s in 0..macros::SLOTS {
            let mut offset = 0usize;
            while offset < macros::SLOT_LEN {
                let k = (macros::SLOT_LEN - offset).min(56);
                let data = if s == 0 {
                    &slot0[offset..offset + k]
                } else {
                    &[0u8; 56][..k]
                };
                replies.push(reply(addr, data));
                addr = addr.wrapping_add(k as u16);
                offset += k;
            }
        }
        let t = MockTransport::with_replies(replies);
        let mut mgr = DeviceManager::new(t);
        mgr.delay_ms = 0;
        let slots = mgr.read_macros().unwrap();
        assert_eq!(slots.len(), 15);
        assert_eq!(macros::decode(&slots[0]), events);
        assert!(macros::decode(&slots[1]).is_empty());
        let sent = mgr.transport.sent_packets();
        assert_eq!(&sent[0][..3], &[0x02, 0xf5, 0x00]);
        assert_eq!(&sent[sent.len() - 1][..3], &[0x02, 0xf5, 0x01]);
    }

    #[test]
    fn falha_de_leitura_ainda_fecha_sessao() {
        let mut t = mock_with_observed_values();
        t.fail_get = true;
        let mut mgr = DeviceManager::new(t);
        mgr.delay_ms = 0;
        assert!(mgr.read_config().is_err());
        let sent = mgr.transport.sent_packets();
        assert_eq!(&sent[sent.len() - 1][..3], &[0x02, 0xf5, 0x01]);
    }
}
