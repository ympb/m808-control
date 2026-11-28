//! Capacidades com nível de evidência. Nunca declarar suporte sem evidência.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evidence {
    ConfirmedLocal,
    Strong,
    Hypothesis,
    Unknown,
    Unsupported,
}

#[derive(Clone, Copy, Debug)]
pub struct Capability {
    pub name: &'static str,
    pub evidence: Evidence,
    pub note: &'static str,
}

pub static CAPABILITIES: &[Capability] = &[
    Capability {
        name: "Identificação USB 04d9:fc5f",
        evidence: Evidence::ConfirmedLocal,
        note: "lsusb + sysfs",
    },
    Capability {
        name: "Interface vendor 0xffa0 (hidraw2)",
        evidence: Evidence::ConfirmedLocal,
        note: "report descriptor de 106 bytes",
    },
    Capability {
        name: "Leitura f2 de configuração",
        evidence: Evidence::ConfirmedLocal,
        note: "resposta 02 08 2c 60 01 00 fa fa 00 validada",
    },
    Capability {
        name: "Perfil ativo",
        evidence: Evidence::ConfirmedLocal,
        note: "0x2c = 0x00 (perfil 1)",
    },
    Capability {
        name: "5 estágios DPI (valores lidos)",
        evidence: Evidence::ConfirmedLocal,
        note: "1200/800/1400/1600/800 CPI pelos códigos de duas tabelas",
    },
    Capability {
        name: "DPI operacional medido",
        evidence: Evidence::Unknown,
        note: "não medido o movimento do cursor",
    },
    Capability {
        name: "Polling gravado",
        evidence: Evidence::ConfirmedLocal,
        note: "0x32 = 0x01 (1000 Hz na tabela)",
    },
    Capability {
        name: "Polling operacional",
        evidence: Evidence::Unknown,
        note: "pode exigir reenumeração; não medido",
    },
    Capability {
        name: "Cor e brilho RGB",
        evidence: Evidence::ConfirmedLocal,
        note: "#ff0000, brilho 3",
    },
    Capability {
        name: "Nome do efeito RGB",
        evidence: Evidence::Hypothesis,
        note: "Dragonize diz neon, mouse_m908 diz rainbow",
    },
    Capability {
        name: "Botões remapeáveis",
        evidence: Evidence::Strong,
        note: "9 slots reconhecidos; slot 3 desconhecido",
    },
    Capability {
        name: "Escrita f3 / commit f1",
        evidence: Evidence::Hypothesis,
        note: "documentado, nunca executado neste projeto",
    },
    Capability {
        name: "Firmware / serial",
        evidence: Evidence::Unsupported,
        note: "iSerial=0; nenhuma interface de versão encontrada",
    },
];

pub fn is_enabled_in_gui(name: &str) -> bool {
    CAPABILITIES
        .iter()
        .find(|c| c.name == name)
        .map(|c| matches!(c.evidence, Evidence::ConfirmedLocal))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recursos_nao_confirmados_nao_habilitam_gui() {
        assert!(is_enabled_in_gui("Perfil ativo"));
        assert!(!is_enabled_in_gui("DPI operacional medido"));
        assert!(!is_enabled_in_gui("Escrita f3 / commit f1"));
        assert!(!is_enabled_in_gui("recurso inexistente"));
    }

    #[test]
    fn lista_tem_evidencias_variadas() {
        assert!(CAPABILITIES
            .iter()
            .any(|c| c.evidence == Evidence::ConfirmedLocal));
        assert!(CAPABILITIES
            .iter()
            .any(|c| c.evidence != Evidence::ConfirmedLocal));
    }
}
