//! Macros onboard: 15 slots de 200 bytes em `0x478 + 200 * slot`.
//!
//! Eventos de 3 bytes, terminados em zero (formato documentado pelo
//! `Dragonize`/RDCfg e pelo `mouse_m908`):
//!   0x84 / 0x04 — tecla down/up (usage HID no 2º byte)
//!   0x81 / 0x01 — botão de mouse down/up (01 esq, 02 dir, 04 meio)
//!   0x06        — delay, u16 little-endian em unidades de 10 ms

use serde::{Deserialize, Serialize};

pub const SLOTS: usize = 15;
pub const SLOT_LEN: usize = 200;
pub const BASE: u16 = 0x0478;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    KeyDown(u8),
    KeyUp(u8),
    MouseDown(u8),
    MouseUp(u8),
    /// Milissegundos; gravado como `ms / 10` (unidade de 10 ms).
    Delay(u32),
}

pub fn decode(slot: &[u8; SLOT_LEN]) -> Vec<Event> {
    let mut out = Vec::new();
    let mut i = 0usize;
    while i + 3 <= SLOT_LEN {
        let kind = slot[i];
        let code = slot[i + 1];
        if kind == 0x00 {
            break;
        }
        match kind {
            0x84 => out.push(Event::KeyDown(code)),
            0x04 => out.push(Event::KeyUp(code)),
            0x81 => out.push(Event::MouseDown(code)),
            0x01 => out.push(Event::MouseUp(code)),
            0x06 => {
                let units = u16::from_le_bytes([code, slot[i + 2]]) as u32;
                out.push(Event::Delay(units * 10));
            }
            _ => break,
        }
        i += 3;
    }
    out
}

pub fn encode(events: &[Event]) -> Option<[u8; SLOT_LEN]> {
    let mut slot = [0u8; SLOT_LEN];
    let mut i = 0usize;
    for ev in events {
        if i + 3 > SLOT_LEN {
            return None;
        }
        match *ev {
            Event::KeyDown(c) => {
                slot[i] = 0x84;
                slot[i + 1] = c;
            }
            Event::KeyUp(c) => {
                slot[i] = 0x04;
                slot[i + 1] = c;
            }
            Event::MouseDown(c) => {
                slot[i] = 0x81;
                slot[i + 1] = c;
            }
            Event::MouseUp(c) => {
                slot[i] = 0x01;
                slot[i + 1] = c;
            }
            Event::Delay(ms) => {
                let units = (ms / 10).clamp(1, u16::MAX as u32) as u16;
                let b = units.to_le_bytes();
                slot[i] = 0x06;
                slot[i + 1] = b[0];
                slot[i + 2] = b[1];
            }
        }
        i += 3;
    }
    Some(slot)
}

pub fn event_label(ev: Event) -> String {
    match ev {
        Event::KeyDown(c) => format!("Tecla 0x{:02x} ↓", c),
        Event::KeyUp(c) => format!("Tecla 0x{:02x} ↑", c),
        Event::MouseDown(0x01) => "Mouse esquerdo ↓".to_string(),
        Event::MouseUp(0x01) => "Mouse esquerdo ↑".to_string(),
        Event::MouseDown(0x02) => "Mouse direito ↓".to_string(),
        Event::MouseUp(0x02) => "Mouse direito ↑".to_string(),
        Event::MouseDown(0x04) => "Mouse meio ↓".to_string(),
        Event::MouseUp(0x04) => "Mouse meio ↑".to_string(),
        Event::MouseDown(c) => format!("Mouse 0x{:02x} ↓", c),
        Event::MouseUp(c) => format!("Mouse 0x{:02x} ↑", c),
        Event::Delay(ms) => format!("Delay {} ms", ms),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_de_eventos() {
        let eventos = vec![
            Event::MouseDown(0x01),
            Event::KeyDown(0x1e),
            Event::Delay(100),
            Event::KeyUp(0x1e),
            Event::MouseUp(0x01),
        ];
        let slot = encode(&eventos).unwrap();
        assert_eq!(decode(&slot), eventos);
        assert_eq!(slot[0], 0x81);
        assert_eq!(slot[3], 0x84);
        assert_eq!(slot[6], 0x06);
        assert_eq!(slot[7], 10); // 100 ms = 10 unidades de 10 ms
    }

    #[test]
    fn slot_vazio_decodifica_vazio() {
        assert!(decode(&[0u8; SLOT_LEN]).is_empty());
    }

    #[test]
    fn endereco_dos_slots() {
        assert_eq!(BASE + 200, 0x0478 + 200);
    }
}
