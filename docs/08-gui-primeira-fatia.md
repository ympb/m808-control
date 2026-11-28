# GUI — primeira fatia (GTK4)

Data: 2026-11-28. Ambiente verificado: CachyOS + Hyprland 0.57.2 + Wayland.

## Stack

- **GTK4 4.24.1** (já instalada no sistema) via crate `gtk4 0.9.7` com feature `v4_12`.
- Sem libadwaita, sem Tauri, sem webview, sem Node no runtime.
- Os crates Rust da GUI foram buscados via Cargo no **build**; o aplicativo final é offline.

## Design system (`src/gui/theme.rs`)

Paleta do master prompt em CSS: fundo `#08090B`, superfícies `#111318`/`#181B22`, borda `#272B35`, texto `#F4F5F7`/`#9298A5`, accent `#8B5CF6`/`#A78BFA`, success/warning/error. Classes reutilizáveis: `.m808-card`, `.m808-card-elevated`, `.m808-sidebar`, `.m808-header`, `.m808-title`, `.m808-value`, `.m808-badge-ok/warn/off`, `button.m808-primary`, `.m808-stage`, `.m808-page`. Tipografia: Inter → Geist → Noto Sans (fallback).

## Janela e páginas (`src/gui/mod.rs`)

- `ApplicationWindow` com `HeaderBar`, botão **Conectar** e botão **Aplicar** (desabilitado, com tooltip explicando que nenhuma escrita será enviada).
- Sidebar fixa e recolhível pelo layout, com 9 entradas: Dashboard, DPI, Lighting, Buttons, Macros, Profiles, Device, Diagnostics, Settings.
- **Dashboard:** status, perfil, DPI ativo, polling gravado (com aviso "não medido"), RGB, resumo e badge "SOMENTE LEITURA".
- **DPI:** 5 estágios lidos, com badge "EDIÇÃO DESABILITADA".
- **Lighting:** cor/brilho/modo lidos, com aviso de que o nome do efeito não foi confirmado.
- **Device:** VID/PID, produto USB, bcdDevice (com aviso de que não é firmware), caminho, interfaces, driver, permissões, serial/firmware indisponíveis e lista de capacidades com nível de evidência.
- **Buttons:** 9 slots editáveis com 54 ações documentadas, agrupadas em categorias no seletor (Básico, DPI e perfil, Mídia, Tecla única, Atalhos, Macros 1–15, Fire key). Cada linha mostra o código real que será gravado, para reduzir confusão. Slot 3 (`01 04 04 02`) e slots 10/11 ficam bloqueados e sinalizados.
- **Macros:** lista dos 15 slots, eventos decodificados, adicionar/remover eventos (mouse, tecla, delay) e "Aplicar macro" com confirmação, backup e commit `0x08`.
- **Profiles:** 5 perfis onboard lidos, botão "Ativar perfil" com commit `0x01`, e salvar/carregar perfis locais em `~/.config/m808-control/profiles/` com schema versionado.
- **Diagnostics:** página informando que o relatório completo está no CLI.

## Edição local e prévia (adicionado depois)

- Página **DPI**: 5 seletores de CPI (valores válidos da tabela de `validation`), 5 toggles de habilitação e seletor de polling.
- Página **Lighting**: roda de cor GTK (`ColorDialogButton`) sincronizada com R/G/B (0–255), brilho (1–3), seletor de efeito e velocidade.
- Efeitos em `src/lighting.rs`, derivados do driver RDCfg/`Dragonize`: Desligado `(00,00)`, Respiração `(01,04)`, Arco-íris/Neon `(01,08)`, Estático `(01,02)`, Onda `(02,00)`, Esteira `(06,00)`, Reativo `(07,00)` e Flash `(01,10)`. A GUI avisa que os nomes/bytes não foram validados visualmente neste M808.
- Ao alterar qualquer controle, a GUI monta um `DeviceConfig` local a partir da última leitura real e chama `ApplyPlan::from_diff()`.
- O header e o Dashboard mostram a contagem de alterações pendentes.
- O card **Prévia de aplicação** mostra os **bytes exatos** de cada pacote que seria enviado (via `plan.packets()`).
- O botão **Aplicar** abre um diálogo de confirmação com os comandos exatos. Após **OK**, ele executa `apply_plan(..., allow_write = true, make_backup = true)`: sessão → escritas `f3` → commits `f1` por bit → fechamento → **releitura para confirmação**.
- Um backup do estado atual é salvo em `~/.config/m808-control/backups/` antes da escrita.
- Se a releitura divergir, a GUI diz "Comandos enviados, mas não confirmados" — nunca finge sucesso.
- Para DPI e polling, o app faz `USBDEVFS_RESET` automaticamente e relê o mouse novamente — o sensor adota o novo valor sem você reconectar ou trocar de estágio. Se o reset falhar, a GUI mostra o erro em vez de fingir sucesso.
- **Conectar automático:** ao abrir, o app procura o mouse, lê a configuração e habilita os controles. Não há mais botão "Conectar"; se o mouse não estiver presente, a GUI mostra o erro.
- O botão **Aplicar** é habilitado automaticamente sempre que há alterações pendentes e desabilitado quando o estado já foi aplicado — não é necessário clicar em Conectar novamente para fazer uma segunda mudança.
- **Settings:** idioma, tema, accent, offline, telemetria, startup e disclaimer de independência.

## Comportamento de acesso ao hardware

- A GUI **não toca no dispositivo ao abrir**. Somente ao clicar em **Conectar** ela faz `detection::scan()` → identifica a interface `0xffa0` → abre `HidrawTransport` → `DeviceManager::read_config()`.
- Clique em Conectar atualiza Dashboard, DPI e Lighting com os valores lidos.
- **Nenhum `SET_REPORT` de escrita (`f3`) nem commit (`f1`) existe na GUI.**

## Verificação executada

- `cargo build` → OK.
- `cargo test --offline` → **41 passed, 0 failed** (nenhuma regressão).
- `GDK_BACKEND=wayland ./target/debug/m808-control --gui` → janela "M808 Control" listada em `hyprctl clients` com `mapped: 1`, `visible: 1`, sem erros no stdout/stderr. O processo foi encerrado com `kill` após a verificação (GUI interativa não foi deixada aberta).

> Nota: o GTK4 também analisa `argv`; por isso a aplicação chama `run_with_args(&["m808-control"])`, passando um argv limpo para o parser do GTK.

## Limitações

- Sem capturas de tela de referência (ícone, `.desktop` e pacote já existem — ver `docs/09-empacotamento.md`).
- Formulários editam apenas estado local; escrita real continua bloqueada até autorização separada e validação do commit `f1`.
- Sem hotplug, sem troca de perfil, sem auto-perfil, sem logs visíveis na UI.
- Accent color ainda não é configurável em runtime (está no CSS).
- A GUI usa apenas o primeiro perfil lido (o ativo).

## Como executar

```sh
cargo build
./target/debug/m808-control --gui
```
