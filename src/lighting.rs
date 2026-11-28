//! Efeitos de iluminação documentados para a família Holtek/RDCfg.
//!
//! Fonte: `Dragonize` (`LED_MODE`, derivado de hid.exe FUN_0040f7f0 e RDCfg
//! FUN_00456d90). Os bytes batem com o valor lido neste mouse
//! (`modo 01 / variante 08`), mas os efeitos não foram validados visualmente
//! no M808 — a GUI deve dizer isso.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Effect {
    pub name: &'static str,
    pub mode: u8,
    pub variant: u8,
}

pub static EFFECTS: &[Effect] = &[
    Effect { name: "Desligado", mode: 0x00, variant: 0x00 },
    Effect { name: "Respiração", mode: 0x01, variant: 0x04 },
    Effect { name: "Arco-íris / Neon", mode: 0x01, variant: 0x08 },
    Effect { name: "Estático", mode: 0x01, variant: 0x02 },
    Effect { name: "Onda", mode: 0x02, variant: 0x00 },
    Effect { name: "Esteira (trail)", mode: 0x06, variant: 0x00 },
    Effect { name: "Reativo", mode: 0x07, variant: 0x00 },
    Effect { name: "Flash", mode: 0x01, variant: 0x10 },
];

/// Velocidades do `Dragonize`: menor byte = mais rápido.
pub static SPEEDS: &[(&str, u8)] = &[("Baixa", 8), ("Média", 5), ("Alta", 2)];

pub fn index_of(mode: u8, variant: u8) -> Option<usize> {
    EFFECTS
        .iter()
        .position(|e| e.mode == mode && e.variant == variant)
}

pub fn speed_index(byte: u8) -> Option<usize> {
    SPEEDS.iter().position(|(_, v)| *v == byte)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn efeito_lido_no_mouse_e_conhecido() {
        // 01 08 foi lido de 0x449 neste M808.
        assert_eq!(index_of(0x01, 0x08), Some(2));
        assert_eq!(EFFECTS[2].name, "Arco-íris / Neon");
    }

    #[test]
    fn efeitos_documentados_tem_bytes_unicos() {
        for (i, a) in EFFECTS.iter().enumerate() {
            for b in EFFECTS.iter().skip(i + 1) {
                assert_ne!((a.mode, a.variant), (b.mode, b.variant));
            }
        }
    }

    #[test]
    fn velocidades() {
        assert_eq!(speed_index(8), Some(0));
        assert_eq!(speed_index(5), Some(1));
        assert_eq!(speed_index(2), Some(2));
        assert_eq!(speed_index(3), None);
    }
}
