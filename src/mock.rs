//! Mock do mouse para testes de protocolo, estado e leitura.

use std::collections::VecDeque;

use crate::error::M808Error;
use crate::transport::Transport;

#[derive(Debug, Clone, Default)]
pub struct MockTransport {
    pub replies: VecDeque<Vec<u8>>,
    pub sent: Vec<Vec<u8>>,
    pub fail_set: bool,
    pub fail_get: bool,
    /// Falhas transitórias: decrementadas a cada SET_REPORT até zerar.
    pub fail_set_remaining: usize,
    /// Atraso simulado em cada operação (para testar timeout).
    pub delay_ms: u64,
}

impl MockTransport {
    pub fn with_replies(replies: Vec<Vec<u8>>) -> Self {
        Self {
            replies: replies.into(),
            ..Default::default()
        }
    }

    pub fn sent_packets(&self) -> &[Vec<u8>] {
        &self.sent
    }

    /// Conta pacotes cujo prefixo bate (ex.: `[0x02, 0xf2]`).
    pub fn count_prefix(&self, prefix: &[u8]) -> usize {
        self.sent
            .iter()
            .filter(|p| p.len() >= prefix.len() && &p[..prefix.len()] == prefix)
            .count()
    }
}

impl Transport for MockTransport {
    fn set_feature(&mut self, data: &[u8], size: usize) -> Result<(), M808Error> {
        if self.delay_ms > 0 {
            std::thread::sleep(std::time::Duration::from_millis(self.delay_ms));
        }
        if self.fail_set {
            return Err(M808Error::Communication("mock: falha no SET_REPORT".into()));
        }
        if self.fail_set_remaining > 0 {
            self.fail_set_remaining -= 1;
            return Err(M808Error::Communication("mock: falha transitória".into()));
        }
        let mut pkt = vec![0u8; size.max(data.len())];
        pkt[..data.len()].copy_from_slice(data);
        self.sent.push(pkt);
        Ok(())
    }

    fn get_feature(&mut self, report_id: u8, size: usize) -> Result<Vec<u8>, M808Error> {
        if self.delay_ms > 0 {
            std::thread::sleep(std::time::Duration::from_millis(self.delay_ms));
        }
        if self.fail_get {
            return Err(M808Error::Timeout);
        }
        match self.replies.pop_front() {
            Some(mut r) => {
                r[0] = report_id;
                Ok(r)
            }
            None => Ok(vec![0u8; size]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registra_pacotes_e_entrega_respostas() {
        let mut m = MockTransport::with_replies(vec![
            vec![0x02, 0x08, 0x2c, 0x60, 0x01, 0, 0xfa, 0xfa, 0x00]
        ]);
        m.set_feature(&[0x02, 0xf2, 0x2c, 0, 1], 16).unwrap();
        let r = m.get_feature(0x02, 16).unwrap();
        assert_eq!(r[0], 0x02);
        assert_eq!(r[8], 0x00);
        assert_eq!(m.count_prefix(&[0x02, 0xf2]), 1);
    }

    #[test]
    fn simula_falhas() {
        let mut m = MockTransport::default();
        m.fail_set = true;
        assert!(m.set_feature(&[0x02], 16).is_err());
        m.fail_set = false;
        m.fail_get = true;
        assert!(matches!(m.get_feature(0x02, 16), Err(M808Error::Timeout)));
    }
}
