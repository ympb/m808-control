# Configuração lida do M808 (sem escrita)

Data: 2026-11-28. Comando executado: `--read-config` (somente `f2`; nenhum `f3`/`f1`).
Backup: `~/.config/m808-control/backups/pre-f2-1795872806.json`.
Evidências: `docs/evidencias/read-config.{txt,json}`.

## Bytes lidos

```text
polling (0x32):              01
estágio DPI ativo (0x42):    00
5 estágios DPI (0x44):       01 1b 00 1b 00 00
                             01 12 00 12 00 00
                             01 1f 00 1f 00 00
                             01 24 00 24 00 00
                             01 12 00 12 00 00
iluminação (0x449):          ff 00 00 01 08 08 03
botões (0x82):               81 00 00 00 | 82 ff 00 00 | 01 04 04 02
                             85 00 00 00 | 84 00 00 00 | 8a 00 00 00
                             89 00 00 00 | 9b 04 00 00 | 8d 00 00 00
                             00 00 00 00 | 00 00 00 00
```

Sessão aberta e fechada com sucesso (`02 f5 00` / `02 f5 01`). Todas as respostas passaram na validação de cabeçalho (`ID 02`, `08`, `LO&~1`, `0x60+HI`).

## Interpretação

### Polling — `0x01`

A tabela de `Dragonize` e de `mouse_m908` mapeia `1 = 1000 Hz`, `2 = 500`, `4 = 250`, `8 = 125`.

- **Valor armazenado no perfil 1: 1000 Hz.**
- **Atenção (Regra 13):** isso é o valor gravado na memória. Não foi medido o intervalo real de interrupções do HID após a leitura; `Dragonize` documenta que uma mudança de polling só é adotada após reenumeração USB. Portanto **não afirmamos que o mouse está operando em 1000 Hz** — apenas que a configuração armazenada diz `0x01`.

### DPI — 5 estágios, todos habilitados

| Estágio | Bytes | Registro X/Y | CPI (tabelas cruzadas) |
|---|---|---|---|
| 1 (ativo) | `01 1b 00 1b 00 00` | `0x001b` | **1200** |
| 2 | `01 12 00 12 00 00` | `0x0012` | **800** |
| 3 | `01 1f 00 1f 00 00` | `0x001f` | **1400** |
| 4 | `01 24 00 24 00 00` | `0x0024` | **1600** |
| 5 | `01 12 00 12 00 00` | `0x0012` | **800** |

Os códigos `0x12`, `0x1b`, `0x1f` e `0x24` aparecem com os mesmos valores CPI nas tabelas de `mouse_m908`/`usb-mouse-config` e no `DPI_TABLE` do `Dragonize` — concordância independente. Estágio ativo lido: `0x00` → estágio 1 (1200 CPI).

**Não foi medido movimento real do cursor.** A decodificação é forte, mas a verificação física (contar pulsos para um DPI conhecido) ainda não foi feita.

### Iluminação — `ff 00 00 01 08 08 03`

| Campo | Valor | Interpretação |
|---|---|---|
| R/G/B | `ff 00 00` | vermelho puro (`#ff0000`) |
| modo | `01` | família de efeitos dinâmicos |
| velocidade (`b4`) | `08` | — |
| variante (`b5`) | `08` | — |
| brilho | `03` | máximo (escala 1–3) |

Divergência de nomenclatura entre projetos para o par `(modo=01, variante=08)`:
- `Dragonize`: **neon**.
- `mouse_m908`: **rainbow / arco-íris**.

Os bytes são idênticos; apenas o nome do efeito difere. **Não rotular o efeito na GUI sem teste visual.**

### Botões — 11 slots lidos

| Slot | Bytes | Interpretação tentativa |
|---|---|---|
| 1 | `81 00 00 00` | clique esquerdo |
| 2 | `82 ff 00 00` | clique direito (byte extra `ff`) |
| 3 | `01 04 04 02` | **código não reconhecido** pelas tabelas conhecidas |
| 4 | `85 00 00 00` | avançar |
| 5 | `84 00 00 00` | voltar |
| 6 | `8a 00 00 00` | DPI+ |
| 7 | `89 00 00 00` | DPI− |
| 8 | `9b 04 00 00` | alternar iluminação |
| 9 | `8d 00 00 00` | trocar perfil |
| 10 | `00 00 00 00` | desabilitado/vago |
| 11 | `00 00 00 00` | desabilitado/vago |

A sequência esquerda/direita/avançar/voltar/DPI+/DPI−/luz/perfil **confirma que o mapa de botões do RDCfg se aplica a este mouse**. O slot 3 (`01 04 04 02`) e os bytes extras do slot 2 precisam de investigação antes de qualquer remapeamento.

## Classificação atualizada

| Recurso | Estado | Evidência |
|---|---|---|
| Polling armazenado | **Confirmado-local (valor bruto)** | `0x32 = 01` → 1000 Hz na tabela |
| Polling operacional real | **Desconhecido** | não medido; reenumeração pode ser necessária |
| 5 estágios DPI e valores | **Confirmado-local (valor bruto)** | bytes lidos; CPI corroborado por duas tabelas |
| Efeito RGB específico | **Parcial** | bytes lidos; nome divergente entre projetos |
| Brilho/cor RGB | **Confirmado-local (valor bruto)** | `#ff0000`, brilho 3 |
| Botões remapeáveis | **Parcial** | 9 slots reconhecidos; slot 3 desconhecido |
| Escrita (`f3`/`f1`) | **Hipótese — nunca executada** | nenhum commit enviado |

## Nota sobre o log

O arquivo `read-config.txt` contém, ao final, a nota padrão "nenhum comando f2 de leitura foi enviado" — ela pertence à seção de `GET_REPORT` ocioso e **não se aplica** à seção "Leitura ampliada", onde os `f2` foram efetivamente enviados. O código foi corrigido (`--read-config` também suprime essa nota) em execuções futuras.
