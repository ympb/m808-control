//! Validação no backend — independente da GUI (Regra 7).
//!
//! A tabela DPI abaixo foi transcrita de `usb-mouse-config` e é compatível com
//! o `DPI_TABLE` do `Dragonize` para os valores verificados neste mouse.

use crate::error::M808Error;

/// `CPI:byte_baixo:byte_alto`, separado por vírgulas.
pub const DPI_CODES: &str = "200:04:00,300:06:00,400:09:00,500:0b:00,600:0d:00,700:0f:00,\
800:12:00,900:14:00,1000:16:00,1100:18:00,1200:1b:00,1300:1d:00,1400:1f:00,1500:21:00,\
1600:24:00,1700:26:00,1800:28:00,1900:2b:00,2000:2d:00,2100:2f:00,2200:31:00,2300:34:00,\
2400:36:00,2500:38:00,2600:3a:00,2700:3d:00,2800:3f:00,2900:41:00,3000:43:00,3100:46:00,\
3200:48:00,3300:4a:00,3400:4d:00,3500:4f:00,3600:51:00,3700:53:00,3800:56:00,3900:58:00,\
4000:5a:00,4100:5c:00,4200:5f:00,4300:61:00,4400:63:00,4500:66:00,4600:68:00,4700:6a:00,\
4800:6c:00,4900:6f:00,5000:71:00,5100:73:00,5200:75:00,5300:78:00,5400:7a:00,5500:7c:00,\
5600:7f:00,5700:81:00,5800:83:00,5900:85:00,6000:87:00,6100:8a:00,6200:8c:00,\
6400:48:01,6600:4a:01,6800:4d:01,7000:4f:01,7200:51:01,7400:53:01,7600:56:01,7800:58:01,\
8000:5a:01,8200:5c:01,8400:5f:01,8600:61:01,8800:63:01,9000:66:01,9200:68:01,9400:6a:01,\
9600:6c:01,9800:6f:01,10000:71:01,10200:73:01,10400:75:01,10600:78:01,10800:7a:01,\
11000:7c:01,11200:7f:01,11400:81:01,11600:83:01,11800:85:01,12000:87:01,12200:8a:01,12400:8c:01";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Polling {
    Hz125,
    Hz250,
    Hz500,
    Hz1000,
}

impl Polling {
    pub fn from_byte(b: u8) -> Option<Self> {
        match b {
            8 => Some(Self::Hz125),
            4 => Some(Self::Hz250),
            2 => Some(Self::Hz500),
            1 => Some(Self::Hz1000),
            _ => None,
        }
    }

    pub fn as_byte(self) -> u8 {
        match self {
            Self::Hz125 => 8,
            Self::Hz250 => 4,
            Self::Hz500 => 2,
            Self::Hz1000 => 1,
        }
    }

    pub fn as_hz(self) -> u32 {
        match self {
            Self::Hz125 => 125,
            Self::Hz250 => 250,
            Self::Hz500 => 500,
            Self::Hz1000 => 1000,
        }
    }
}

fn parse_dpi_table() -> impl Iterator<Item = (u32, u8, u8)> {
    DPI_CODES.split(',').filter_map(|entry| {
        let mut p = entry.split(':');
        let cpi = p.next()?.parse::<u32>().ok()?;
        let lo = u8::from_str_radix(p.next()?, 16).ok()?;
        let hi = u8::from_str_radix(p.next()?, 16).ok()?;
        Some((cpi, lo, hi))
    })
}

/// Teto da configuração do M808-RGB: sensor `0xcff`, faixa de índice `1..=92`
/// extraída do `RDCfg.exe` (`models_data.rs` do Dragonize, bcd 0x0100–0x01ff).
pub const M808_MAX_DPI: u32 = 12200;

/// Converte CPI para o par de registradores conhecido. Retorna None se o valor
/// não estiver na tabela validada — nunca inventa um código.
pub fn dpi_encode(cpi: u32) -> Option<(u8, u8)> {
    parse_dpi_table()
        .find(|(c, _, _)| *c == cpi)
        .map(|(_, lo, hi)| (lo, hi))
}

pub fn dpi_decode(lo: u8, hi: u8) -> Option<u32> {
    parse_dpi_table()
        .find(|(_, l, h)| *l == lo && *h == hi)
        .map(|(c, _, _)| c)
}

/// Valores CPI aceitos, em ordem — para popular seletores na GUI.
pub fn all_dpi_values() -> Vec<u32> {
    parse_dpi_table().map(|(c, _, _)| c).collect()
}

pub fn validate_dpi(cpi: u32) -> Result<(), M808Error> {
    if cpi > M808_MAX_DPI {
        return Err(M808Error::Validation(format!(
            "DPI {} excede o máximo do M808 ({} CPI)",
            cpi, M808_MAX_DPI
        )));
    }
    if dpi_encode(cpi).is_some() {
        Ok(())
    } else {
        Err(M808Error::Validation(format!(
            "DPI {} não está na tabela validada (200–{})",
            cpi, M808_MAX_DPI
        )))
    }
}

pub fn validate_stage_index(index: usize) -> Result<(), M808Error> {
    if index < 5 {
        Ok(())
    } else {
        Err(M808Error::Validation("estágio DPI deve ser 0..4".to_string()))
    }
}

pub fn validate_stage_count(n: usize) -> Result<(), M808Error> {
    if (1..=5).contains(&n) {
        Ok(())
    } else {
        Err(M808Error::Validation("o mouse suporta de 1 a 5 estágios DPI".to_string()))
    }
}

pub fn validate_polling(byte: u8) -> Result<Polling, M808Error> {
    Polling::from_byte(byte).ok_or_else(|| {
        M808Error::Validation(format!("polling inválido: 0x{:02x}", byte))
    })
}

pub fn validate_brightness(v: u8) -> Result<(), M808Error> {
    if (1..=3).contains(&v) {
        Ok(())
    } else {
        Err(M808Error::Validation("brilho deve ser 1..3".to_string()))
    }
}

pub fn validate_rgb(r: u8, g: u8, b: u8) -> Result<(), M808Error> {
    let _ = (r, g, b); // qualquer triple é válido
    Ok(())
}

/// Primeiro byte de um mapeamento de botão conhecido (`Dragonize`/RDCfg).
pub fn is_known_button_code(first: u8) -> bool {
    matches!(first,
        0x00 | 0x81 | 0x82 | 0x83 | 0x84 | 0x85 | 0x88 | 0x89 | 0x8a | 0x8b | 0x8c |
        0x8d | 0x8e | 0x8f | 0x90 | 0x91 | 0x92 | 0x94 | 0x95 | 0x97 | 0x98 | 0x99 |
        0x9a | 0x9b)
}

pub const MACRO_SLOTS: usize = 15;
pub const MACRO_MAX_ACTIONS: usize = 67;

pub fn validate_macro_slot(slot: usize) -> Result<(), M808Error> {
    if slot < MACRO_SLOTS {
        Ok(())
    } else {
        Err(M808Error::Validation("slot de macro deve ser 0..14".to_string()))
    }
}

pub fn validate_macro_actions(n: usize) -> Result<(), M808Error> {
    if n <= MACRO_MAX_ACTIONS {
        Ok(())
    } else {
        Err(M808Error::Validation(format!(
            "macro excede {} ações",
            MACRO_MAX_ACTIONS
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dpi_codes_confirmados_no_mouse() {
        assert_eq!(dpi_encode(800), Some((0x12, 0x00)));
        assert_eq!(dpi_encode(1200), Some((0x1b, 0x00)));
        assert_eq!(dpi_encode(1400), Some((0x1f, 0x00)));
        assert_eq!(dpi_encode(1600), Some((0x24, 0x00)));
        assert_eq!(dpi_decode(0x1b, 0x00), Some(1200));
        assert_eq!(dpi_decode(0x48, 0x01), Some(6400));
    }

    #[test]
    fn dpi_fora_da_tabela_e_rejeitado() {
        assert!(validate_dpi(1234).is_err());
        assert!(validate_dpi(0).is_err());
        assert!(validate_dpi(12500).is_err());
        assert!(validate_dpi(12200).is_ok());
        assert!(validate_dpi(12400).is_err()); // fora da faixa do M808
        assert!(validate_dpi(1000).is_ok());
    }

    #[test]
    fn polling_valido() {
        assert_eq!(validate_polling(1).unwrap(), Polling::Hz1000);
        assert_eq!(validate_polling(8).unwrap(), Polling::Hz125);
        assert!(validate_polling(3).is_err());
        assert_eq!(Polling::Hz500.as_byte(), 2);
        assert_eq!(Polling::Hz250.as_hz(), 250);
    }

    #[test]
    fn estagios_e_brilho() {
        assert!(validate_stage_index(4).is_ok());
        assert!(validate_stage_index(5).is_err());
        assert!(validate_stage_count(5).is_ok());
        assert!(validate_stage_count(0).is_err());
        assert!(validate_brightness(3).is_ok());
        assert!(validate_brightness(0).is_err());
    }

    #[test]
    fn botoes_conhecidos() {
        assert!(is_known_button_code(0x81));
        assert!(is_known_button_code(0x8d));
        assert!(!is_known_button_code(0x01)); // slot 3 lido do mouse
    }

    #[test]
    fn macros_limites() {
        assert!(validate_macro_slot(14).is_ok());
        assert!(validate_macro_slot(15).is_err());
        assert!(validate_macro_actions(67).is_ok());
        assert!(validate_macro_actions(68).is_err());
    }
}
