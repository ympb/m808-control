# Auditoria — Macros e DPI vs. software original

Data: 2026-01-12 (sessão de retomada). Fontes: `Dragonize` (Rust, derivado de `RDCfg.exe`/`hid.exe`), `mouse_m908`/`usb-mouse-config`, e leitura real do M808.

## DPI — está igual ao original?

**Sim, na codificação.** O modelo do seu mouse é `m808-rgb`, `pid fc5f`, `bcdDevice 0x0120` (faixa `0x0100–0x01ff`). O `RDCfg.exe` usa o **sensor `0xcff`** com estes parâmetros extraídos do driver:

- 5 estágios em `base+4+6*i`;
- estágio ativo em `base+2`;
- tabela CPI→registro: 200 → `0x04`, 800 → `0x12`, 1200 → `0x1b`, 1400 → `0x1f`, 1600 → `0x24`, …, 6200 → `0x8c`, 6400 → `0x148`, …, 12400 → `0x18c`.

Esses códigos são **byte a byte idênticos** à tabela que já usávamos (transcrita de `usb-mouse-config`), e também ao `DPI_TABLE` do `Dragonize`. Os valores lidos do seu mouse (1200/800/1400/1600/800) decodificam corretamente.

### Diferença corrigida

O driver original limita o slider do M808 ao índice `1..=92` da tabela, ou seja **200–12200 CPI**. Nossa validação aceitava até 12400 (um passo além do permitido). Agora:

```rust
pub const M808_MAX_DPI: u32 = 12200;
```

`validate_dpi(12400)` falha; `validate_dpi(12200)` passa.

### O que ainda não é "prova física"

A codificação está confirmada por três fontes independentes e pela leitura do hardware. A medição do movimento real do cursor com DPI conhecido ainda não foi feita — você já relatou que a troca funciona após o Apply/reset.

## Botões — bug corrigido

O `RDCfg.exe` não guarda os botões em blocos contíguos. Para o M808 são **8 botões** em `0x42,0x46,0x4a,0x4e,0x52,0x56,0x5a,0x5e` e **roda up/down** em `0x9a,0x9e` (offsets relativos à base do perfil). Estávamos lendo 11 blocos contíguos a partir de `0x42`, o que deixava a roda fora e inventava dois slots vazos.

Corrigido em `buttons::SLOT_OFFSETS`, na leitura (`DeviceManager`) e na escrita (`ApplyPlan`). O slot 3 (`01 04 04 02`) continua bloqueado por não termos o código.

## Macros — o que o original mostra e o que temos

| Recurso do gerenciador original | Nossa GUI | Observação |
|---|---|---|
| 15 slots | ✅ | lidos de `0x478 + 200*slot`; escrita em chunks de 56 bytes com endereço avançando (bug corrigido em 0.1.6) |
| Novo / limpar slot | ✅ | botão "Limpar slot" |
| Gravar / parar | ✅ | usa `EventControllerKey`; **só com a janela em foco** (Wayland não tem hook global — mesma limitação do Dragonize). Eventos aparecem com nome legível: `Espaço ↓`, `Enter ↑`, `A ↓` etc. |
| Gravar delays | ✅ | opção "Gravar delays" |
| Delay padrão (ms) | ✅ | campo + uso na gravação/inserção |
| Loop count 1–255 | ✅ | `91 SLOT LOOPS` |
| Repetir enquanto segurado | ✅ | `91 SLOT|0x80 FF FF` |
| Repetir até pressionar de novo | ✅ | `91 SLOT|0x40 FF FF` |
| Inserir tecla (down/up) | ✅ | usage HID |
| Botões de mouse (down/up) | ✅ | esquerdo/direito/meio |
| Inserir delay | ✅ | com o delay padrão |
| Excluir evento | ✅ | selecionado |
| Mover para cima/baixo | ✅ | eventos selecionados |
| Duplicar | ✅ | |
| Copiar / recortar / colar | ✅ | clipboard interno |
| Editar delay/valor | ✅ | botão "Editar selecionado" + campo de código |
| Salvar/carregar macro | ✅ (JSON) | **não é o formato `.MSMACRO` do original** — é `~/.config/m808-control/macros/*.json` com schema |
| Nome por macro | ✅ | |
| Número de ações/tempo total | parcial | aparece no diálogo de Apply, não como painel permanente |
| Ctrl+wheel sobre linha de delay | ❌ | não implementado |
| Atalhos Del / Ctrl+C/X/V / Ctrl+↑ | ❌ | não implementados (atalhos globais da GUI) |
| Duplo-clique na linha de delay | parcial | edição feita pelo campo + botão |
| Gravação global do teclado | ❌ | impossível no Wayland sem portal; original no Windows usa hook global via `hid.exe` |

### Formato de evento confirmado

Eventos de 3 bytes, terminados por zeros:

- `84/04` — tecla down/up (usage HID);
- `81/01` — mouse down/up (`01` esq, `02` dir, `04` meio);
- `06` — delay, `u16` little-endian em unidades de 10 ms.

O `mouse_m908` também descreve `02` (movimento) e `ff` (repeat), mas o `Dragonize`/RDCfg não os usa para esta família e **não os validamos no M808**. Por isso não são oferecidos — não vamos gravar bytes desconhecidos no mouse.

## Resumo

- DPI: **igual ao original**, com teto corrigido para 12200.
- Botões: endereços corrigidos para o layout real do M808.
- Macros: quase todo o gerenciador original foi reproduzido; faltam apenas atalhos de teclado da GUI, Ctrl+wheel e o formato `.MSMACRO`.
