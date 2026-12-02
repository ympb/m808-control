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

/// Como a macro é disparada pelo botão ao qual foi atribuída.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MacroMode {
    /// Executa a sequência `loops` vezes.
    Loop,
    /// Repete enquanto o botão está segurado.
    WhileHeld,
    /// Repete até o botão ser pressionado de novo.
    Toggle,
}

/// Metadados que o gerenciador original mostra por macro.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MacroMeta {
    pub name: String,
    pub mode: MacroMode,
    pub loops: u32,
    pub record_delay: bool,
    pub use_default_delay: bool,
    pub default_delay: u32,
}

impl Default for MacroMeta {
    fn default() -> Self {
        Self {
            name: String::new(),
            mode: MacroMode::Loop,
            loops: 1,
            record_delay: true,
            use_default_delay: true,
            default_delay: 10,
        }
    }
}

/// Código de atribuição de macro em um botão (`91 SLOT FLAGS LOOPS`).
pub fn binding(slot: u8, mode: MacroMode, loops: u32) -> [u8; 4] {
    match mode {
        MacroMode::WhileHeld => [0x91, slot | 0x80, 0xff, 0xff],
        MacroMode::Toggle => [0x91, slot | 0x40, 0xff, 0xff],
        MacroMode::Loop => {
            let n = loops.clamp(1, 255) as u16;
            [0x91, slot, n as u8, (n >> 8) as u8]
        }
    }
}

pub fn parse_binding(b: [u8; 4]) -> Option<(u8, MacroMode, u32)> {
    if b[0] != 0x91 {
        return None;
    }
    let flags = b[1];
    let slot = flags & 0x3f;
    if flags & 0x80 != 0 {
        Some((slot, MacroMode::WhileHeld, u16::MAX as u32))
    } else if flags & 0x40 != 0 {
        Some((slot, MacroMode::Toggle, u16::MAX as u32))
    } else {
        Some((slot, MacroMode::Loop, u16::from_le_bytes([b[2], b[3]]) as u32))
    }
}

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

/// Converte um caractere Unicode em usage HID (para gravação de teclas).
pub fn char_to_usage(c: char) -> Option<u8> {
    let lower = c.to_ascii_lowercase();
    if lower.is_ascii_lowercase() {
        return Some(0x04 + (lower as u8 - b'a'));
    }
    if c.is_ascii_digit() {
        return Some(if c == '0' {
            0x27
        } else {
            0x1e + (c as u8 - b'1')
        });
    }
    match c {
        '\r' | '\n' => Some(0x28),
        ' ' => Some(0x2c),
        '\t' => Some(0x2b),
        '\u{0008}' => Some(0x2a),
        _ => None,
    }
}

/// Nome legível de um usage HID de teclado (o que o software original mostra).
pub fn usage_name(c: u8) -> String {
    if (0x04..=0x1d).contains(&c) {
        return ((b'A' + (c - 0x04)) as char).to_string();
    }
    if (0x1e..=0x26).contains(&c) {
        return ((b'1' + (c - 0x1e)) as char).to_string();
    }
    match c {
        0x00 => "nenhum".into(),
        0x27 => "0".into(),
        0x28 => "Enter".into(),
        0x29 => "Esc".into(),
        0x2a => "Backspace".into(),
        0x2b => "Tab".into(),
        0x2c => "Espaço".into(),
        0x2d => "-".into(),
        0x2e => "=".into(),
        0x2f => "[".into(),
        0x30 => "]".into(),
        0x31 => "\\".into(),
        0x32 => "#".into(),
        0x33 => ";".into(),
        0x34 => "'".into(),
        0x35 => "`".into(),
        0x36 => ",".into(),
        0x37 => ".".into(),
        0x38 => "/".into(),
        0x39 => "Caps Lock".into(),
        0x3a..=0x45 => format!("F{}", c - 0x3a + 1),
        0x46 => "Print Screen".into(),
        0x47 => "Scroll Lock".into(),
        0x48 => "Pause".into(),
        0x49 => "Insert".into(),
        0x4a => "Home".into(),
        0x4b => "Page Up".into(),
        0x4c => "Delete".into(),
        0x4d => "End".into(),
        0x4e => "Page Down".into(),
        0x4f => "→".into(),
        0x50 => "←".into(),
        0x51 => "↓".into(),
        0x52 => "↑".into(),
        0xe0 => "Ctrl esq".into(),
        0xe1 => "Shift esq".into(),
        0xe2 => "Alt esq".into(),
        0xe3 => "Win esq".into(),
        0xe4 => "Ctrl dir".into(),
        0xe5 => "Shift dir".into(),
        0xe6 => "Alt dir".into(),
        0xe7 => "Win dir".into(),
        _ => format!("tecla-0x{:02x}", c),
    }
}

pub fn event_label(ev: Event) -> String {
    match ev {
        Event::KeyDown(c) => format!("{} ↓", usage_name(c)),
        Event::KeyUp(c) => format!("{} ↑", usage_name(c)),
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
    fn gravação_de_caracteres() {
        assert_eq!(char_to_usage(' '), Some(0x2c)); // Espaço
        assert_eq!(char_to_usage('a'), Some(0x04));
        assert_eq!(char_to_usage('A'), Some(0x04));
        assert_eq!(char_to_usage('1'), Some(0x1e));
        assert_eq!(char_to_usage('\n'), Some(0x28)); // Enter
        assert_eq!(char_to_usage('ç'), None);
    }

    #[test]
    fn nomes_de_teclas() {
        assert_eq!(usage_name(0x2c), "Espaço");
        assert_eq!(usage_name(0x28), "Enter");
        assert_eq!(usage_name(0x04), "A");
        assert_eq!(usage_name(0x1e), "1");
        assert_eq!(usage_name(0x3a), "F1");
        assert_eq!(event_label(Event::KeyDown(0x2c)), "Espaço ↓");
        assert_eq!(event_label(Event::Delay(100)), "Delay 100 ms");
    }

    #[test]
    fn modos_de_disparo() {
        let l = binding(2, MacroMode::Loop, 5);
        assert_eq!(l, [0x91, 2, 5, 0]);
        assert_eq!(parse_binding(l), Some((2, MacroMode::Loop, 5)));
        let w = binding(0, MacroMode::WhileHeld, 1);
        assert_eq!(w, [0x91, 0x80, 0xff, 0xff]);
        let t = binding(14, MacroMode::Toggle, 1);
        assert_eq!(t, [0x91, 0x4e, 0xff, 0xff]);
        assert_eq!(parse_binding([0x81, 0, 0, 0]), None);
    }

    #[test]
    fn endereco_dos_slots() {
        assert_eq!(BASE + 200, 0x0478 + 200);
    }
}
