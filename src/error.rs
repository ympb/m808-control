//! Mensagens de erro compreensíveis (seção 26 do master prompt).

use thiserror::Error;

#[derive(Debug, Error)]
pub enum M808Error {
    #[error("Redragon M808 não encontrado. Verifique a conexão USB.")]
    NotFound,

    #[error("Não foi possível acessar o dispositivo. Verifique as permissões USB/HID.")]
    PermissionDenied,

    #[error("Outro programa está utilizando a interface de configuração do mouse.")]
    Busy,

    #[error("O dispositivo foi identificado, mas ainda não possui suporte confirmado.")]
    Unsupported,

    #[error("Esta função não é suportada pelo hardware ou protocolo identificado.")]
    FunctionNotSupported(String),

    #[error("O dispositivo não respondeu dentro do tempo esperado.")]
    Timeout,

    #[error("Não foi possível concluir a comunicação com o mouse: {0}")]
    Communication(String),

    #[error("Os dados foram enviados, mas não foi possível confirmar o estado no dispositivo.")]
    Unconfirmed,

    #[error("Configuração inválida: {0}")]
    Validation(String),

    #[error("Falha de persistência: {0}")]
    Persistence(String),

    #[error("Dispositivo desconectado durante a operação.")]
    Disconnected,
}

impl M808Error {
    /// Converte erros de I/O em mensagens úteis, sem expor códigos crus ao usuário.
    pub fn from_io(e: &std::io::Error) -> Self {
        match e.raw_os_error() {
            Some(1) | Some(13) => Self::PermissionDenied,
            Some(16) => Self::Busy,
            Some(110) => Self::Timeout,
            Some(19) => Self::Disconnected,
            Some(25) => Self::Unsupported,
            _ => Self::Communication(e.to_string()),
        }
    }

    /// Detalhes técnicos para a seção "Detalhes" da UI.
    pub fn technical(&self) -> String {
        format!("{:?}", self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn erro_de_permissao_e_compreensivel() {
        let e = M808Error::PermissionDenied;
        assert!(e.to_string().contains("permissões USB/HID"));
    }

    #[test]
    fn mapeia_errno() {
        let e = std::io::Error::from_raw_os_error(13);
        assert!(matches!(M808Error::from_io(&e), M808Error::PermissionDenied));
        let e = std::io::Error::from_raw_os_error(110);
        assert!(matches!(M808Error::from_io(&e), M808Error::Timeout));
    }
}
