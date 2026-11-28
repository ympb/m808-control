//! Codificação/decodificação do protocolo Holtek/RDCfg confirmado no M808.
//!
//! Formato verificado em 2026-11-28 neste exemplar:
//!   sessão:     02 f5 00 / 02 f5 01   (SET_REPORT, 16 bytes)
//!   leitura:    ID f2 LO HI LEN       (SET_REPORT) + GET_REPORT
//!   resposta:   ID 08 LO&~1 60+HI LEN 00 fa fa DADOS
//!   escrita:    ID f3 LO HI LEN 00 00 00 DADOS   (não executada neste projeto ainda)
//!   commit:     02 f1 02 MASK                   (não executado ainda)

use crate::error::M808Error;

pub const VID: u16 = 0x04d9;
pub const PID: u16 = 0xfc5f;

pub const REPORT_2: u8 = 0x02;
pub const REPORT_3: u8 = 0x03;
pub const SIZE_2: usize = 16;
pub const SIZE_3: usize = 64;

pub const ACTIVE_PROFILE: u16 = 0x002c;
pub const POLLING: u16 = 0x0032;
pub const PROFILE_BASE: [u16; 5] = [0x0040, 0x0100, 0x01b0, 0x0260, 0x0310];
pub const DPI_OFFSET: u16 = 0x04;
pub const BUTTON_OFFSET: u16 = 0x0042;
pub const LED_BASE: u16 = 0x0449;
pub const MACRO_BASE: u16 = 0x0478;
pub const MACRO_SLOT_LEN: usize = 200;

pub fn padded_packet(data: &[u8], size: usize) -> Result<Vec<u8>, M808Error> {
    if data.is_empty() || data.len() > size || size > SIZE_3 {
        return Err(M808Error::Validation("tamanho de pacote inválido".to_string()));
    }
    let mut buf = vec![0u8; size];
    buf[..data.len()].copy_from_slice(data);
    Ok(buf)
}

pub fn session_packet(open: bool) -> Vec<u8> {
    padded_packet(&[REPORT_2, 0xf5, if open { 0x00 } else { 0x01 }], SIZE_2)
        .expect("constantes válidas")
}

pub fn commit_packet(mask: u8) -> Vec<u8> {
    padded_packet(&[REPORT_2, 0xf1, 0x02, mask], SIZE_2).expect("constantes válidas")
}

pub fn choose_report(n: usize) -> (u8, usize) {
    if n <= 8 {
        (REPORT_2, SIZE_2)
    } else {
        (REPORT_3, SIZE_3)
    }
}

pub fn read_packet(report_id: u8, addr: u16, len: usize) -> Result<Vec<u8>, M808Error> {
    let (id, size) = if report_id == REPORT_2 {
        (REPORT_2, SIZE_2)
    } else if report_id == REPORT_3 {
        (REPORT_3, SIZE_3)
    } else {
        return Err(M808Error::FunctionNotSupported(format!(
            "report 0x{:02x}",
            report_id
        )));
    };
    if len == 0 || len > 56 {
        return Err(M808Error::Validation("leitura f2 deve ser 1..56 bytes".to_string()));
    }
    padded_packet(&[id, 0xf2, addr as u8, (addr >> 8) as u8, len as u8], size)
}

pub fn write_packet(addr: u16, data: &[u8]) -> Result<Vec<u8>, M808Error> {
    if data.is_empty() || data.len() > 56 {
        return Err(M808Error::Validation("escrita f3 deve ser 1..56 bytes".to_string()));
    }
    let (id, size) = choose_report(data.len());
    let header = [id, 0xf3, addr as u8, (addr >> 8) as u8, data.len() as u8, 0, 0, 0];
    let mut payload = Vec::with_capacity(size);
    payload.extend_from_slice(&header);
    payload.extend_from_slice(data);
    padded_packet(&payload, size)
}

/// Valida o cabeçalho da resposta de leitura. O dado começa em `buf[8]`.
pub fn validate_reply(buf: &[u8], addr: u16) -> Result<(), M808Error> {
    if buf.len() < 8 {
        return Err(M808Error::Communication("resposta f2 truncada".to_string()));
    }
    if buf[1] != 0x08 {
        return Err(M808Error::Communication("resposta f2 sem marca 0x08".to_string()));
    }
    if buf[2] != (addr as u8 & 0xfe) {
        return Err(M808Error::Communication("resposta f2 com LO divergente".to_string()));
    }
    if buf[3].wrapping_sub(0x60) != (addr >> 8) as u8 {
        return Err(M808Error::Communication("resposta f2 com HI divergente".to_string()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pacotes_de_sessao() {
        assert_eq!(&session_packet(true)[..3], &[0x02, 0xf5, 0x00]);
        assert_eq!(&session_packet(false)[..3], &[0x02, 0xf5, 0x01]);
        assert_eq!(session_packet(true).len(), 16);
        assert_eq!(&commit_packet(0x02)[..4], &[0x02, 0xf1, 0x02, 0x02]);
    }

    #[test]
    fn pacote_de_leitura_do_perfil_ativo() {
        let p = read_packet(REPORT_2, ACTIVE_PROFILE, 1).unwrap();
        assert_eq!(&p[..5], &[0x02, 0xf2, 0x2c, 0x00, 0x01]);
        assert_eq!(p.len(), 16);
        let p3 = read_packet(REPORT_3, 0x0044, 30).unwrap();
        assert_eq!(&p3[..5], &[0x03, 0xf2, 0x44, 0x00, 0x1e]);
        assert_eq!(p3.len(), 64);
    }

    #[test]
    fn resposta_observada_e_validada() {
        let resposta = [0x02, 0x08, 0x2c, 0x60, 0x01, 0x00, 0xfa, 0xfa, 0x00];
        assert!(validate_reply(&resposta, ACTIVE_PROFILE).is_ok());
        assert!(validate_reply(&resposta, POLLING).is_err());
        let mut errada = resposta;
        errada[1] = 0x09;
        assert!(validate_reply(&errada, ACTIVE_PROFILE).is_err());
    }

    #[test]
    fn escrita_f3_nao_e_executada_mas_e_codificada() {
        let p = write_packet(0x0044, &[1, 2, 3]).unwrap();
        assert_eq!(&p[..8], &[0x02, 0xf3, 0x44, 0x00, 0x03, 0, 0, 0]);
        assert_eq!(&p[8..11], &[1, 2, 3]);
        assert_eq!(p.len(), 16);
    }

    #[test]
    fn limites_de_bloco() {
        assert_eq!(choose_report(8), (REPORT_2, SIZE_2));
        assert_eq!(choose_report(30), (REPORT_3, SIZE_3));
        assert!(read_packet(REPORT_2, 0, 0).is_err());
    }
}
