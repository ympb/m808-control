//! Ações de botão suportadas pelo protocolo Holtek/RDCfg (`Dragonize`/RDCfg).
//!
//! Apenas códigos documentados entram na lista. O slot 3 do M808 foi lido como
//! `01 04 04 02` (desconhecido) e fica bloqueado.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Basico,
    Dpi,
    Midia,
    Teclado,
    Atalhos,
    Macros,
    Fire,
}

impl Category {
    pub fn name(self) -> &'static str {
        match self {
            Self::Basico => "Básico",
            Self::Dpi => "DPI e perfil",
            Self::Midia => "Mídia",
            Self::Teclado => "Tecla única",
            Self::Atalhos => "Atalhos",
            Self::Macros => "Macros",
            Self::Fire => "Fire key",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Action {
    pub name: &'static str,
    pub bytes: [u8; 4],
    pub category: Category,
    pub hint: &'static str,
}

macro_rules! a {
    ($name:expr, $b0:expr, $b1:expr, $b2:expr, $b3:expr, $cat:expr, $hint:expr) => {
        Action { name: $name, bytes: [$b0, $b1, $b2, $b3], category: $cat, hint: $hint }
    };
}

pub static ACTIONS: &[Action] = &[
    // Básico
    a!("Desabilitado", 0x00, 0, 0, 0, Category::Basico, "Sem ação"),
    a!("Clique esquerdo", 0x81, 0, 0, 0, Category::Basico, "Clique esquerdo"),
    a!("Clique direito", 0x82, 0, 0, 0, Category::Basico, "Clique direito"),
    a!("Clique direito (original)", 0x82, 0xff, 0, 0, Category::Basico, "Clique direito — byte lido do M808"),
    a!("Botão do meio", 0x83, 0, 0, 0, Category::Basico, "Botão do meio"),
    a!("Voltar", 0x84, 0, 0, 0, Category::Basico, "Botão voltar"),
    a!("Avançar", 0x85, 0, 0, 0, Category::Basico, "Botão avançar"),
    a!("Scroll up", 0x8b, 0, 0, 0, Category::Basico, "Roda para cima"),
    a!("Scroll down", 0x8c, 0, 0, 0, Category::Basico, "Roda para baixo"),
    // DPI e perfil
    a!("Ciclo DPI", 0x88, 0, 0, 0, Category::Dpi, "Alterna estágios"),
    a!("DPI+", 0x8a, 0, 0, 0, Category::Dpi, "Próximo estágio"),
    a!("DPI-", 0x89, 0, 0, 0, Category::Dpi, "Estágio anterior"),
    a!("Trocar perfil", 0x8d, 0, 0, 0, Category::Dpi, "Cicla perfis"),
    a!("Polling+", 0x97, 0, 0, 0, Category::Dpi, "Aumenta polling"),
    a!("Polling-", 0x98, 0, 0, 0, Category::Dpi, "Reduz polling"),
    a!("Snipe 800 DPI", 0x9a, 0x01, 0x12, 0x12, Category::Dpi, "DPI temporário ao segurar"),
    a!("Alternar luz", 0x9b, 0x04, 0, 0, Category::Dpi, "Liga/desliga RGB"),
    // Mídia
    a!("Play/Pause", 0x8e, 0x01, 0xcd, 0, Category::Midia, "Mídia"),
    a!("Parar", 0x8e, 0x01, 0xb7, 0, Category::Midia, "Mídia"),
    a!("Faixa anterior", 0x8e, 0x01, 0xb6, 0, Category::Midia, "Mídia"),
    a!("Próxima faixa", 0x8e, 0x01, 0xb5, 0, Category::Midia, "Mídia"),
    a!("Volume+", 0x8e, 0x01, 0xe9, 0, Category::Midia, "Mídia"),
    a!("Volume-", 0x8e, 0x01, 0xea, 0, Category::Midia, "Mídia"),
    a!("Mudo", 0x8e, 0x01, 0xe2, 0, Category::Midia, "Mídia"),
    // Tecla única
    a!("Enter", 0x90, 0, 0x28, 0, Category::Teclado, "HID 0x28"),
    a!("Esc", 0x90, 0, 0x29, 0, Category::Teclado, "HID 0x29"),
    a!("Espaço", 0x90, 0, 0x2c, 0, Category::Teclado, "HID 0x2c"),
    a!("Tab", 0x90, 0, 0x2b, 0, Category::Teclado, "HID 0x2b"),
    a!("Backspace", 0x90, 0, 0x2a, 0, Category::Teclado, "HID 0x2a"),
    // Atalhos
    a!("Ctrl+C", 0x8f, 0x01, 0x06, 0, Category::Atalhos, "Copiar"),
    a!("Ctrl+V", 0x8f, 0x01, 0x19, 0, Category::Atalhos, "Colar"),
    a!("Ctrl+X", 0x8f, 0x01, 0x1b, 0, Category::Atalhos, "Recortar"),
    a!("Ctrl+A", 0x8f, 0x01, 0x04, 0, Category::Atalhos, "Selecionar tudo"),
    a!("Alt+Tab", 0x8f, 0x04, 0x2b, 0, Category::Atalhos, "Trocar janela"),
    a!("Win+E", 0x8f, 0x08, 0x08, 0, Category::Atalhos, "Explorador"),
    a!("Win+D", 0x8f, 0x08, 0x07, 0, Category::Atalhos, "Mostrar desktop"),
    a!("Win+L", 0x8f, 0x08, 0x0f, 0, Category::Atalhos, "Bloquear"),
    // Macros (1..15, execução única)
    a!("Macro 1", 0x91, 0x00, 0x01, 0, Category::Macros, "Executa 1 vez"),
    a!("Macro 2", 0x91, 0x01, 0x01, 0, Category::Macros, "Executa 1 vez"),
    a!("Macro 3", 0x91, 0x02, 0x01, 0, Category::Macros, "Executa 1 vez"),
    a!("Macro 4", 0x91, 0x03, 0x01, 0, Category::Macros, "Executa 1 vez"),
    a!("Macro 5", 0x91, 0x04, 0x01, 0, Category::Macros, "Executa 1 vez"),
    a!("Macro 6", 0x91, 0x05, 0x01, 0, Category::Macros, "Executa 1 vez"),
    a!("Macro 7", 0x91, 0x06, 0x01, 0, Category::Macros, "Executa 1 vez"),
    a!("Macro 8", 0x91, 0x07, 0x01, 0, Category::Macros, "Executa 1 vez"),
    a!("Macro 9", 0x91, 0x08, 0x01, 0, Category::Macros, "Executa 1 vez"),
    a!("Macro 10", 0x91, 0x09, 0x01, 0, Category::Macros, "Executa 1 vez"),
    a!("Macro 11", 0x91, 0x0a, 0x01, 0, Category::Macros, "Executa 1 vez"),
    a!("Macro 12", 0x91, 0x0b, 0x01, 0, Category::Macros, "Executa 1 vez"),
    a!("Macro 13", 0x91, 0x0c, 0x01, 0, Category::Macros, "Executa 1 vez"),
    a!("Macro 14", 0x91, 0x0d, 0x01, 0, Category::Macros, "Executa 1 vez"),
    a!("Macro 15", 0x91, 0x0e, 0x01, 0, Category::Macros, "Executa 1 vez"),
    // Fire key (configuração fixa: 3 repetições, 10 ms)
    a!("Fire esquerdo ×3", 0x99, 0x81, 0x03, 0x01, Category::Fire, "3 cliques, 10 ms"),
    a!("Fire direito ×3", 0x99, 0x82, 0x03, 0x01, Category::Fire, "3 cliques, 10 ms"),
    a!("Fire meio ×3", 0x99, 0x84, 0x03, 0x01, Category::Fire, "3 cliques, 10 ms"),
];

pub fn index_of(bytes: [u8; 4]) -> Option<usize> {
    ACTIONS.iter().position(|a| a.bytes == bytes)
}

pub fn category_indices(cat: Category) -> Vec<usize> {
    ACTIONS
        .iter()
        .enumerate()
        .filter(|(_, a)| a.category == cat)
        .map(|(i, _)| i)
        .collect()
}

/// Endereços relativos à base do perfil, extraídos do `RDCfg.exe` para o
/// M808-RGB (`models_data.rs` do Dragonize): 8 botões + roda up/down.
/// A roda NÃO fica logo após os 8 botões — por isso ler 11 blocos contíguos
/// estava errado.
pub static SLOT_OFFSETS: [u16; 10] = [
    0x42, 0x46, 0x4a, 0x4e, 0x52, 0x56, 0x5a, 0x5e, 0x9a, 0x9e,
];

pub static SLOT_LABELS: &[&str] = &[
    "Botão 1 (esquerdo)",
    "Botão 2 (direito)",
    "Botão 3 (código desconhecido)",
    "Botão 4",
    "Botão 5",
    "Botão 6",
    "Botão 7",
    "Botão 8",
    "Scroll up",
    "Scroll down",
];

pub fn slot_is_editable(i: usize, bytes: [u8; 4]) -> bool {
    // Slot 3 tem código não reconhecido no nosso exemplar.
    if i == 2 || i >= SLOT_OFFSETS.len() {
        return false;
    }
    // Atribuições de macro (91 SLOT FLAGS LOOPS) têm bytes variáveis e
    // devem continuar editáveis — antes ficavam cinzas.
    crate::macros::parse_binding(bytes).is_some() || index_of(bytes).is_some()
}

/// Índice na ACTIONS da entrada "Macro N" para um slot de macro.
pub fn macro_action_index(slot: u8) -> Option<usize> {
    ACTIONS
        .iter()
        .position(|a| a.bytes[0] == 0x91 && a.bytes[1] == slot)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn botoes_lidos_sao_reconhecidos() {
        assert_eq!(index_of([0x81, 0, 0, 0]), Some(1));
        assert!(index_of([0x8d, 0, 0, 0]).is_some());
        assert!(index_of([0x9b, 4, 0, 0]).is_some());
        assert_eq!(index_of([0x01, 4, 4, 2]), None);
    }

    #[test]
    fn novas_funcoes_documentadas() {
        assert!(index_of([0x8e, 0x01, 0xcd, 0]).is_some()); // play/pause
        assert!(index_of([0x8f, 0x01, 0x06, 0]).is_some()); // Ctrl+C
        assert!(index_of([0x91, 0x00, 0x01, 0]).is_some()); // macro 1
        assert!(index_of([0x99, 0x81, 0x03, 0x01]).is_some()); // fire
        assert_eq!(ACTIONS.len(), 55);
    }

    #[test]
    fn categorias_nao_vazias() {
        for cat in [
            Category::Basico,
            Category::Dpi,
            Category::Midia,
            Category::Teclado,
            Category::Atalhos,
            Category::Macros,
            Category::Fire,
        ] {
            assert!(!category_indices(cat).is_empty());
        }
    }

    #[test]
    fn slot_3_nao_editavel() {
        assert!(!slot_is_editable(2, [0x01, 4, 4, 2]));
        assert!(slot_is_editable(0, [0x81, 0, 0, 0]));
        // A roda tem endereço próprio e é editável mesmo com código 0.
        assert!(slot_is_editable(9, [0, 0, 0, 0]));
        // Botão com macro (como o botão 8) não pode ficar cinza.
        assert!(slot_is_editable(7, [0x91, 0x80, 0xff, 0xff]));
        assert!(macro_action_index(0).is_some());
        assert!(index_of([0x82, 0xff, 0, 0]).is_some());
        assert_eq!(SLOT_OFFSETS[8], 0x9a);
        assert_eq!(SLOT_OFFSETS[9], 0x9e);
    }
}
