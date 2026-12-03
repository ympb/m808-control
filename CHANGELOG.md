# Changelog

## 0.3.4 — 2026-12-04

- Aba DPI com 5 barras editáveis, toggle de estágio e valor em CPI.
- Botão Apply da GUI clássica agora aplica alterações com confirmação, backup e verificação.
- Valores DPI lidos do mouse preenchem as barras ao abrir.

## 0.3.3 — 2026-12-04

- Removido o texto “Clique em Conectar” da aba DPI (a leitura é automática).
- Botões de atalho Buttons / Macro / Profile na barra inferior para recuperar os editores sem quebrar as 4 abas do original.

## 0.3.2 — 2026-12-04

- Ajustes de posicionamento para ficar mais idêntico ao original: 4 abas largas, mouse e lista de botões mais à direita, sliders e polling no painel direito, perfis dentro do painel.
- Seletor de polling mostra o valor real lido do mouse.

## 0.3.1 — 2026-12-04

- Modo clássico com layout fixo (padrão): cabeçalho com logo/emblema/RGB, abas, mouse ilustrado, lista de 11 botões, painel de status, perfis e barra de ações — bem mais próximo do software original.
- `M808_MODERN=1` mantém a interface anterior disponível.
- Páginas Buttons/Macro/Profile reaproveitam os editores funcionais dentro do layout clássico.

## 0.3.0 — 2026-12-03

- GUI reformulada no formato do software original: cabeçalho com logo/emblema/"RGB GAMING MOUSE", barra de abas horizontais (General, DPI, Light, Buttons, Macro, Profile, Info), paleta cinza-escuro + vermelho e botões de ação vermelhos.
- Barra inferior com 5 perfis e ações Save as / Load / Restore / Cancel / Apply.
- Info reúne Device, Diagnostics e Settings.
- Aviso de independência mantido na página Info e na documentação.

## 0.2.0-2 — 2026-12-03

- Nome de ícone trocado para `redragon-m808-control` para evitar o cache do DMS; o launcher agora mostra o dragão vermelho oficial.

## 0.2.0 — 2026-12-03

- Logo oficial da Redragon (SVG do site oficial, autorizado pelo usuário) adotado como ícone do app e do `.desktop`.
- Nome exibido trocado para **REDRAGON Gaming Mouse**, igual ao software original. O pacote/repositório continua `m808-control`.
- Cabeçalho da GUI agora mostra o logotipo ao lado do nome.
- Aviso de projeto independente mantido na documentação e na página Settings.

## 0.1.9 — 2026-12-03

- Botão 2 (clique direito) deixa de ficar cinza: reconhecemos a variante real `82 ff 00 00` lida do M808.
- A dica do botão com macro mostra os bytes reais da atribuição (`91 80 ff ff`) em vez dos bytes genéricos da ação.
- Removidos números de botão das dicas das ações (estavam trocados).
- Flag de depuração `M808_PAGE=buttons` para abrir a GUI numa página específica.

## 0.1.8 — 2026-12-03

- Botões com atribuição de macro (ex.: botão 8 com `91 80 ff ff`) não aparecem mais cinzas na página Buttons; o seletor agora mostra "Macro N" e continua editável.

## 0.1.7 — 2026-12-02

- Comando `--fix-macro-button` para mover a macro do botão 7 para o botão 8 e restaurar o botão 7 como DPI−, com backup e verificação por releitura.
- `--dump-config` agora mostra "Macro N" quando o botão tem uma atribuição de macro.

## 0.1.6 — 2026-12-02

- **Corrigido o bug que deixava as macros vazias**: os chunks de 56 bytes da escrita `f3` eram todos enviados para o mesmo endereço; o último (zeros) apagava os eventos. Agora o endereço avança em `chunk.len()`.
- Teste de regressão verifica os quatro endereços usados por um slot de 200 bytes.
- Teste controlado `--test-macro` confirmou: macro gravada e relida com sucesso no hardware.

## 0.1.5 — 2026-12-02

- Gravação de macro usa controller de teclado na fase **Capture** e intercepta as teclas enquanto Record está ativo — antes, o campo de texto as consumia e a macro ficava vazia.
- Ao ativar Record, o foco vai para a lista de eventos; ao gravar, as teclas não são digitadas no campo de nome.
- Aplicar macro vazia agora é bloqueado com aviso.
- Binário ganhou `--dump-config` e `--dump-macros` (somente leitura) para conferir o que está gravado no mouse.

## 0.1.4 — 2026-12-02

- Eventos de macro mostram **nomes reais de tecla** (Espaço, Enter, A, F1, setas etc.) em vez de `tecla-0x2c`.
- Gravação usa o mesmo conversor de caractere→usage HID, com teste para Espaço/Enter/letras/dígitos.
- Escrita de macros agora faz **reenumeração USB** automática, como o `Dragonize`, para o firmware adotar os slots gravados.
- Após aplicar, a GUI avisa que é preciso atribuir a macro a um botão na página Buttons.

## 0.1.3 — 2026-12-01

- Macro Manager refeito no formato do software original: coluna **Assign Macro** (nomes, + Nova / - Excluir) e coluna **Key Combination** (eventos), com **Record / Stop / Save**, repeat, delay automático e botões de mover/editar/excluir.
- Corrigidos empréstimos `RefCell` que faziam a GUI abortar ao atualizar os campos da macro.

## 0.1.2 — 2026-12-01

- DPI: teto corrigido para **12200 CPI** (faixa oficial do M808-RGB, sensor `0xcff`).
- Botões: leitura/escrita nos endereços reais do modelo (8 botões + roda em `0x9a/0x9e`) — os slots da roda estavam errados.
- Macros: nome, modo (N vezes / enquanto segurado / alternar), loops 1–255, delay padrão, gravar delays, gravação de teclas com a janela em foco, mover/duplicar/copiar/recortar/colar/editar/excluir eventos, limpar slot e biblioteca local em JSON.
- Auditoria documentada em `docs/10-auditoria-macros-dpi.md`.

## 0.1.1 — 2026-11-28

- Backup passa a ser **um único arquivo** (`~/.config/m808-control/backups/latest.json`), sobrescrito a cada operação, contendo configuração e macros juntos.
- Evidências e código sanitizados: sem caminhos pessoais absolutos no repositório.

## 0.1.0 — 2026-11-28

Primeira versão de desenvolvimento (não é um release público).

### Adicionado

- Relatórios das Fases 0–2: ambiente, identificação do hardware e pesquisa de projetos.
- Regra udev restrita a `04d9:fc5f` (`GROUP="wheel", MODE="0660"`) e scripts de instalação/remoção.
- CLI `m808-control-diag` (Rust, somente leitura): detecção, report descriptors, `GET_REPORT`, exportação TXT/JSON.
- Engenharia reversa responsável: sessão `f5`, leitura `f2`, cabeçalho de resposta validado no hardware.
- Backend Rust: protocolo, validação, transporte hidraw, detecção, estado, dispositivo, mock, persistência, capacidades, fila de comandos e fluxo `apply` com `dry_run`.
- GUI GTK4: design system AMOLED, sidebar, Dashboard, DPI, Lighting, Device, Settings e páginas desabilitadas com motivo.
- Edição local na GUI (DPI, polling, RGB) ligada ao `ApplyPlan`, com prévia dos bytes exatos.
- Aplicação real: confirmação explícita → backup → sessão → `f3` → commit `f1` por bit → releitura para confirmar.
- Reenumeração USB automática (`USBDEVFS_RESET`) após mudanças de DPI/polling, para o sensor adotar o valor imediatamente sem reconexão manual.
- Botão Aplicar passou a acompanhar as alterações pendentes: depois de aplicar, basta editar de novo e clicar em Aplicar — não é preciso reconectar.
- Conexão automática na abertura: botão "Conectar" removido.
- Roda de cor GTK na página Lighting, sincronizada com R/G/B, e seletor de velocidade.
- Efeitos do driver RDCfg/Dragonize (Desligado, Respiração, Arco-íris/Neon, Estático, Onda, Esteira, Reativo, Flash) com aviso de que não foram validados visualmente no M808.
- Página Buttons: 9 slots editáveis com **54 ações documentadas** agrupadas por categoria (básico, DPI/perfil, mídia, tecla única, atalhos, macros 1–15 e fire key). Slot 3 desconhecido e slots 10/11 bloqueados. Seletor agora mostra o código real de cada ação ao lado.
- Macros: leitura dos 15 slots × 200 bytes, decodificação/edição de eventos e escrita com commit `0x08`.
- Profiles: leitura dos 5 perfis onboard, ativação com commit `0x01`, salvar/carregar perfis locais em JSON versionado.
- Layout responsivo: Dashboard 2×2, tamanho mínimo explícito e expansão do conteúdo (evita cortes em janelas ladrilhadas).
- Regra opcional do Hyprland para abrir a janela flutuando e centralizada (`packaging/hyprland/30-m808-control.conf`).
- Identidade própria (SVG + PNG), entrada `.desktop`, PKGBUILD para CachyOS/Arch e LICENSE GPL-3.0-or-later.

### Não incluído

- Escrita real no mouse (`f3`/`f1`).
- Troca de perfil, remapeamento de botões, macros, perfis de exemplo e backup/restauração completos.
- Hotplug, logs na UI, auto-perfil, ícone na bandeja e AppImage.

### Verificações

- `cargo test --offline`: 41 testes, 0 falhas.
- `cargo build`: OK; janela GTK listada no Hyprland/Wayland.
- Comandos `f2` de leitura executados no mouse real; nenhuma configuração alterada.
