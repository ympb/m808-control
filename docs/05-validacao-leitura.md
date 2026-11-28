# Validação de comunicação — leitura de feature reports

Data: 2026-11-28. **Nenhum `SET_REPORT` foi enviado.** Nenhuma configuração foi alterada.

## Permissões resolvidas

Regra instalada em `/etc/udev/rules.d/99-m808-control.rules`:

```text
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="04d9", ATTRS{idProduct}=="fc5f", GROUP="wheel", MODE="0660", TAG+="uaccess"
SUBSYSTEM=="usb", ATTR{idVendor}=="04d9", ATTR{idProduct}=="fc5f", GROUP="wheel", MODE="0660", TAG+="uaccess"
```

- `TAG+="uaccess"` sozinho marcou a TAG (`TAGS=:uaccess:seat:`) mas **não criou ACL** neste CachyOS (`getfacl` mostrava `other::---`). Por isso `GROUP="wheel", MODE="0660"` foi necessário; o usuário `barg` já está em `wheel`.
- `udevadm trigger --action=add --subsystem-match=hidraw` não reaplicou permissões em nós já existentes; foi preciso disparar `add` no próprio `/sys/bus/hid/devices/0003:04D9:FC5F.000N/hidraw/hidrawN`. O script `install-udev.sh` foi corrigido para fazer isso.
- Estado final: `/dev/hidraw0..2` = `660 root:wheel`, `rw-usuário=true`.

## Descritores lidos com sucesso

O ioctl `HIDIOCGRDESC` retorna `size=0` neste kernel/driver, embora `HIDIOCGRDESCSIZE` funcione (67/47/106). O CLI passou a usar `/sys/bus/hid/devices/<id>/report_descriptor` como fallback.

| hidraw | Descritor | Página `0xffa0` | Feature reports |
|---|---|---|---|
| `hidraw0` | 67 B | não | — |
| `hidraw1` | 47 B | não | — |
| `hidraw2` | 106 B | **sim** | ID `0x02` (15 B), `0x03` (63 B), `0x04` (255 B), `0x05` (1023 B), `0x06` (2047 B) |

## Respostas obtidas (`GET_REPORT`, somente leitura)

Todos os reports retornaram **8 bytes**, independentemente do tamanho solicitado:

```text
Report ID 0x02 (pedido 16 B)  → 02 08 e2 60 00 00 fa fa
Report ID 0x03 (pedido 64 B)  → 03 08 ea 60 00 00 fa fa
Report ID 0x04 (pedido 256 B) → 04 08 f2 60 00 00 fa fa
Report ID 0x05 (pedido 1024 B)→ 05 08 fa 60 00 00 fa fa
Report ID 0x06 (pedido 2048 B)→ 06 08 02 61 00 00 fa fa
```

Repetindo `GET_REPORT` no ID `0x02`:

```text
sequência 1/3 → 02 08 0a 61 00 00 fa fa
sequência 2/3 → 02 08 12 61 00 00 fa fa
sequência 3/3 → 02 08 1a 61 00 00 fa fa
```

O byte 2 (LO) avança de **8 em 8** a cada leitura (`e2 → ea → f2 → fa → 02 61 → 0a 61 → ...`).

## Interpretação (cuidadosa)

O formato `ID 08 LO HI LEN 00 fa fa` é **compatível** com o cabeçalho de resposta de leitura documentado pelo projeto `Dragonize` para a família Holtek/RDCfg:

> `ID 08 LO&~1 60+HI LEN 00 fa fa DATA`

Isso é uma **evidência forte de que o protocolo da família se aplica a este PID**. Porém:

1. **Não enviamos o comando de leitura `f2`.** O `GET_REPORT` sozinho parece devolver um cabeçalho ocioso/padrão (LEN = 0, sem dados). O contador que avança sugere um ponteiro interno de leitura sendo incrementado.
2. **Nenhuma configuração foi lida.** Não sabemos ainda o perfil ativo, DPI, polling ou RGB reais do mouse.
3. O tamanho real do report 0x02 parece ser **8 bytes**, não os 15 declarados no descritor — divergência a investigar antes de escrever qualquer coisa.
4. Para prosseguir seriam necessários `SET_REPORT` (abrir sessão `02 f5 00`, enviar `f2`) — **isso exige nova autorização** e deve vir acompanhado de backup integral do estado atual.

## Classificação atualizada

| Item | Antes | Agora |
|---|---|---|
| Canal de configuração via feature reports | Evidência-forte | **Confirmado-local** (dispositivo responde) |
| Formato de resposta Holtek (`08 ... fa fa`) | Hipótese | **Evidença-forte local** |
| Capacidades (DPI/RGB/polling/botões/macros) | Hipótese | **Hipótese** (inalterado — nada lido ainda) |
| Escrita no dispositivo | Não autorizada | **Não autorizada** (nenhum SET_REPORT enviado) |

## Arquivos de evidência

- `docs/evidencias/diag-initial.txt` — relatório completo em texto.
- `docs/evidencias/diag-initial.json` — mesmo relatório em JSON (schema_version 1).
- `tools/m808-control-diag/README.md` — uso e limitations da ferramenta.

## Leitura real autorizada — perfil ativo (`0x2c`)

Com autorização explícita do usuário, foi executada uma leitura mínima:

1. **Backup prévio** salvo em `~/.config/m808-control/backups/pre-f2-1795872599.json` (estado bruto observado antes do comando).
2. Sessão aberta: `SET_REPORT` 16 bytes com `02 f5 00` (no `hidraw2`).
3. **Um único** comando de leitura: `SET_REPORT` 16 bytes com `02 f2 2c 00 01`.
4. `GET_REPORT` no ID `0x02`, 16 bytes solicitados.
5. Sessão fechada: `02 f5 01` (confirmado ok).

Resposta recebida (**9 bytes**):

```text
02 08 2c 60 01 00 fa fa 00
```

Validação byte a byte:

| Byte | Valor | Esperado pelo protocolo | Resultado |
|---|---|---|---|
| 0 | `02` | Report ID 0x02 | ✅ |
| 1 | `08` | marca de resposta de leitura | ✅ |
| 2 | `2c` | `LO & ~1` do endereço pedido (`0x2c`) | ✅ |
| 3 | `60` | `0x60 + HI` (HI = 0) | ✅ |
| 4 | `01` | LEN = 1 byte solicitado | ✅ |
| 5–7 | `00 fa fa` | assinatura da resposta | ✅ |
| 8 | `00` | dado lido em `0x2c` | perfil ativo = 1 (0-based 0) |

**Conclusão:** o protocolo Holtek/RDCfg está **confirmado neste exemplar específico** para leitura. O perfil ativo lido do mouse é o **perfil 1**. Nenhum campo de configuração foi escrito; nenhuma DPI, polling, RGB, botão ou macro foi alterado.

> Nota sobre o log: a linha "Somente leitura. Nenhum `SET_REPORT` foi enviado." aparece na seção de `GET_REPORT` ocioso do arquivo `read-active-profile.txt` e refere-se **apenas àquela seção**. Os `SET_REPORT` de sessão e de `f2` estão registrados na seção "Leitura controlada" logo abaixo. O código foi corrigido para evitar essa ambiguidade em execuções futuras.

### Classificação atualizada

| Item | Antes | Agora |
|---|---|---|
| Protocolo de leitura (`f2`) neste M808 | Hipótese | **Confirmado-local** |
| Perfil ativo | Desconhecido | **Confirmado-local: perfil 1** |
| DPI/polling/RGB/botões/macros | Hipótese | **Hipótese** (ainda não lidos) |

Evidências: `docs/evidencias/read-active-profile.{txt,json}` e o backup em `~/.config/m808-control/backups/`.

## Testes

`cargo test --release` → **5 passed, 0 failed** (parser do descritor real, detecção `0xffa0`, tamanhos de report, hex, JSON). `cargo build --release` → OK.
