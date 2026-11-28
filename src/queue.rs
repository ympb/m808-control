//! Fila segura de comandos: serialização, timeout, retry controlado,
//! rate limit, cancelamento, validação e registro de resultados.
//!
//! Nenhum comando é enviado daqui sem passar pela validação do comando.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use crate::error::M808Error;
use crate::transport::Transport;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandKind {
    Set { payload: Vec<u8>, size: usize },
    Get { report_id: u8, size: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationRule {
    None,
    FeaturePacket,
    FeatureRead,
}

#[derive(Debug, Clone)]
pub struct QueuedCommand {
    pub label: String,
    pub kind: CommandKind,
    pub timeout_ms: u64,
    pub max_retries: u32,
    pub validation: ValidationRule,
}

impl QueuedCommand {
    pub fn set(label: &str, payload: Vec<u8>, size: usize) -> Self {
        Self {
            label: label.to_string(),
            kind: CommandKind::Set { payload, size },
            timeout_ms: 1000,
            max_retries: 1,
            validation: ValidationRule::FeaturePacket,
        }
    }

    pub fn get(label: &str, report_id: u8, size: usize) -> Self {
        Self {
            label: label.to_string(),
            kind: CommandKind::Get { report_id, size },
            timeout_ms: 1000,
            max_retries: 1,
            validation: ValidationRule::FeatureRead,
        }
    }

    fn validate(&self) -> Result<(), M808Error> {
        match self.validation {
            ValidationRule::None => Ok(()),
            ValidationRule::FeaturePacket => match &self.kind {
                CommandKind::Set { payload, size } if payload.is_empty() => {
                    Err(M808Error::Validation(format!("{}: pacote vazio", self.label)))
                }
                CommandKind::Set { payload, size } if payload.len() > *size || *size > 64 => {
                    Err(M808Error::Validation(format!("{}: tamanho inválido", self.label)))
                }
                _ => Ok(()),
            },
            ValidationRule::FeatureRead => match &self.kind {
                CommandKind::Get { size, .. } if *size == 0 || *size > 64 => {
                    Err(M808Error::Validation(format!("{}: leitura inválida", self.label)))
                }
                _ => Ok(()),
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutcomeStatus {
    Planned,
    Sent,
    Failed,
    Cancelled,
    Skipped,
    ValidationFailed,
    Timeout,
}

#[derive(Debug, Clone)]
pub struct Outcome {
    pub label: String,
    pub status: OutcomeStatus,
    pub attempts: u32,
    pub elapsed_ms: u128,
    pub detail: Option<String>,
}

pub struct CommandQueue<'a, T: Transport> {
    pub transport: &'a mut T,
    pub pending: VecDeque<QueuedCommand>,
    pub outcomes: Vec<Outcome>,
    /// Intervalo mínimo entre comandos (evita spam USB).
    pub min_interval: Duration,
    cancelled: bool,
    last_sent: Option<Instant>,
}

impl<'a, T: Transport> CommandQueue<'a, T> {
    pub fn new(transport: &'a mut T) -> Self {
        Self {
            transport,
            pending: VecDeque::new(),
            outcomes: Vec::new(),
            min_interval: Duration::from_millis(8),
            cancelled: false,
            last_sent: None,
        }
    }

    pub fn enqueue(&mut self, cmd: QueuedCommand) {
        self.pending.push_back(cmd);
    }

    pub fn cancel(&mut self) {
        self.cancelled = true;
        while let Some(cmd) = self.pending.pop_front() {
            self.outcomes.push(Outcome {
                label: cmd.label,
                status: OutcomeStatus::Skipped,
                attempts: 0,
                elapsed_ms: 0,
                detail: Some("fila cancelada".to_string()),
            });
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled
    }

    pub fn pending_len(&self) -> usize {
        self.pending.len()
    }

    pub fn run_all(&mut self) -> &[Outcome] {
        while let Some(cmd) = self.pending.pop_front() {
            if self.cancelled {
                self.outcomes.push(Outcome {
                    label: cmd.label,
                    status: OutcomeStatus::Skipped,
                    attempts: 0,
                    elapsed_ms: 0,
                    detail: Some("fila cancelada".to_string()),
                });
                continue;
            }

            if let Err(e) = cmd.validate() {
                self.outcomes.push(Outcome {
                    label: cmd.label,
                    status: OutcomeStatus::ValidationFailed,
                    attempts: 0,
                    elapsed_ms: 0,
                    detail: Some(e.to_string()),
                });
                continue;
            }

            if let Some(last) = self.last_sent {
                let elapsed = last.elapsed();
                if elapsed < self.min_interval {
                    std::thread::sleep(self.min_interval - elapsed);
                }
            }

            let start = Instant::now();
            let mut attempts = 0u32;
            let mut result: Result<(), M808Error> = Err(M808Error::Communication("não executado".into()));
            while attempts <= cmd.max_retries {
                attempts += 1;
                result = match &cmd.kind {
                    CommandKind::Set { payload, size } => {
                        self.transport.set_feature(payload, *size)
                    }
                    CommandKind::Get { report_id, size } => {
                        self.transport.get_feature(*report_id, *size).map(|_| ())
                    }
                };
                if result.is_ok() {
                    break;
                }
                if attempts <= cmd.max_retries {
                    std::thread::sleep(Duration::from_millis(2 * attempts as u64));
                }
            }
            let elapsed = start.elapsed();
            self.last_sent = Some(Instant::now());

            let status = if elapsed.as_millis() > cmd.timeout_ms as u128 {
                OutcomeStatus::Timeout
            } else if result.is_ok() {
                OutcomeStatus::Sent
            } else {
                OutcomeStatus::Failed
            };

            self.outcomes.push(Outcome {
                label: cmd.label,
                status,
                attempts,
                elapsed_ms: elapsed.as_millis(),
                detail: result.err().map(|e| e.to_string()),
            });
        }
        &self.outcomes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::MockTransport;

    #[test]
    fn comandos_sao_serializados_na_ordem() {
        let mut t = MockTransport::default();
        {
            let mut q = CommandQueue::new(&mut t);
            q.min_interval = Duration::ZERO;
            q.enqueue(QueuedCommand::set("sessao", vec![2, 0xf5, 0], 16));
            q.enqueue(QueuedCommand::set("f2", vec![2, 0xf2, 0x2c, 0, 1], 16));
            q.enqueue(QueuedCommand::set("fechar", vec![2, 0xf5, 1], 16));
            let outcomes = q.run_all();
            assert_eq!(outcomes.len(), 3);
            assert!(outcomes.iter().all(|o| o.status == OutcomeStatus::Sent));
        }
        let sent = t.sent_packets();
        assert_eq!(&sent[0][..3], &[2, 0xf5, 0]);
        assert_eq!(&sent[1][..5], &[2, 0xf2, 0x2c, 0, 1]);
        assert_eq!(&sent[2][..3], &[2, 0xf5, 1]);
    }

    #[test]
    fn retry_controlado() {
        let mut t = MockTransport::default();
        t.fail_set_remaining = 1;
        let mut q = CommandQueue::new(&mut t);
        q.min_interval = Duration::ZERO;
        q.enqueue(QueuedCommand::set("f2", vec![2, 0xf2, 0x2c, 0, 1], 16));
        let outcomes = q.run_all().to_vec();
        assert_eq!(outcomes[0].status, OutcomeStatus::Sent);
        assert_eq!(outcomes[0].attempts, 2);
    }

    #[test]
    fn validacao_antes_do_envio() {
        let mut t = MockTransport::default();
        let mut q = CommandQueue::new(&mut t);
        q.min_interval = Duration::ZERO;
        q.enqueue(QueuedCommand::set("vazio", Vec::new(), 16));
        let outcomes = q.run_all().to_vec();
        assert_eq!(outcomes[0].status, OutcomeStatus::ValidationFailed);
        assert!(t.sent_packets().is_empty());
    }

    #[test]
    fn cancelamento_pula_pendentes() {
        let mut t = MockTransport::default();
        let mut q = CommandQueue::new(&mut t);
        q.min_interval = Duration::ZERO;
        q.enqueue(QueuedCommand::set("a", vec![2, 0xf5, 0], 16));
        q.enqueue(QueuedCommand::set("b", vec![2, 0xf2, 0x2c, 0, 1], 16));
        q.cancel();
        assert_eq!(q.pending_len(), 0);
        let outcomes = q.run_all().to_vec();
        assert_eq!(outcomes.len(), 2);
        assert!(outcomes.iter().all(|o| o.status == OutcomeStatus::Skipped));
        assert!(t.sent_packets().is_empty());
    }

    #[test]
    fn timeout_e_reportado_como_nao_confirmado() {
        let mut t = MockTransport::default();
        t.delay_ms = 5;
        let mut cmd = QueuedCommand::set("lento", vec![2, 0xf5, 0], 16);
        cmd.timeout_ms = 1;
        let mut q = CommandQueue::new(&mut t);
        q.min_interval = Duration::ZERO;
        q.enqueue(cmd);
        let outcomes = q.run_all().to_vec();
        assert_eq!(outcomes[0].status, OutcomeStatus::Timeout);
    }
}
