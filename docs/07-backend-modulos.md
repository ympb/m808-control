# Backend — primeira fatia implementada

Data: 2026-11-28. **Nenhuma GUI. Nenhuma escrita no dispositivo (`f3`/`f1`).**

## Crate

`Cargo.toml` na raiz, biblioteca `m808_control` + binário mínimo `m808-control`.
Dependências: `serde`, `serde_json`, `thiserror`. Compila com `cargo build --offline`.

## Módulos

| Módulo | Responsabilidade |
|---|---|
| `error.rs` | `M808Error` com mensagens compreensíveis e mapeamento de errno; `technical()` para "Detalhes" |
| `validation.rs` | Tabela DPI de 200–12400 CPI (transcrita de `usb-mouse-config`, compatível com `Dragonize`), polling, brilho, slots de macro, códigos de botão conhecidos. Nunca inventa código DPI |
| `protocol.rs` | Constantes e encoders: sessão `02 f5`, leitura `f2`, escrita `f3` (codificada, **não enviada**), commit `f1` (codificado, **não enviado**); validação de cabeçalho `08 LO HI LEN 00 fa fa` |
| `transport.rs` | Trait `Transport` (SET/GET feature) + implementação `HidrawTransport` com ioctl direto, sem crate USB externa |
| `detection.rs` | Varredura `/sys/bus/hid/devices` filtrando `04d9:fc5f`, leitura do descritor, identificação da interface `0xffa0` |
| `state.rs` | `Origin` (Real/Enviado/Confirmado/Local/Pendente/Desconhecido/Simulado), `Observed<T>`, `AppState` com transições explícitas |
| `device.rs` | `DeviceManager::read_config()` — lê perfil ativo e seus campos com `f2`, fecha sessão mesmo em erro |
| `queue.rs` | Fila serial: validação antes do envio, timeout medido, retry limitado, rate limit, cancelamento com registro e `Outcome` por comando |
| `apply.rs` | `ApplyPlan::from_diff()` + `apply_plan()` — planeja, valida, opcionalmente envia, relê e confirma apenas os campos alterados |
| `mock.rs` | `MockTransport` com fila de respostas e registro de pacotes enviados |
| `persistence.rs` | `~/.config/m808-control/{profiles,backups,logs}`, envelope com `schema_version`, validação de nomes |
| `capabilities.rs` | Tabela estática com nível de evidência; `is_enabled_in_gui()` só habilita `ConfirmedLocal` |

## Testes

`cargo test --offline` → **41 passed, 0 failed**.

Inclui:
- DPI: códigos lidos no mouse (`0x12=800`, `0x1b=1200`, `0x1f=1400`, `0x24=1600`) e rejeição de valores fora da tabela.
- Protocolo: pacotes de sessão/leitura/escrita e validação da resposta real `02 08 2c 60 01 00 fa fa 00`.
- Detecção: parser do descritor real e identificação da página `0xffa0`.
- Estado: real ≠ enviado ≠ confirmado; edição gera pendente sem alterar o real; confirmação sincroniza.
- Device manager: leitura dos valores observados no mouse via mock; sessão fechada mesmo quando a leitura falha.
- Persistência: save/load com schema, backup versionado, nomes inseguros rejeitados.
- Fila: ordem de envio, retry transitório (2 tentativas), validação antes de enviar, cancelamento registrado, timeout.
- Apply: diff gera apenas mudanças com codificação conhecida, CPI inválido é rejeitado, `dry_run` envia zero pacotes, aplicação via mock envia sessão/escritas/fechamento e confirma por releitura.

## Decisões

- **Sem crate `rusb`/`hidapi`**: o transporte usa ioctl HID direto (o mesmo mecanismo validado pelo CLI de diagnóstico), evitando dependências não presentes em cache e mantendo o acesso independente do compositor.
- **Sem Tokio**: a comunicação é serial e curta. A fila segura será implementada de forma síncrona antes de qualquer async.
- **Leitura de um perfil por vez**: `read_config()` lê o perfil ativo, não os 5 — evita spam USB e respeita o que foi autorizado.
- **`f3`/`f1` codificados mas nunca enviados**: a GUI não terá escrita habilitada até decisão explícita e backup/restauração validados.
- **`cpi: Option<u32>`**: código de registro desconhecido não é apresentado como CPI 0.

## Limitações desta fatia

- O commit `f1` é enviado **por bit**, na ordem do `Dragonize`: `0x02, 0x10, 0x01, 0x04, 0x08`. A confirmação final vem sempre de releitura; se divergir, o relatório diz "enviado, mas não confirmado".
- Troca de perfil ativo ainda não tem implementação de escrita.
- Mudanças de DPI/polling **reenumeram automaticamente** via `USBDEVFS_RESET` (`transport::usb_reset`), o mesmo procedimento do `Dragonize`. O `ApplyReport.needs_reconnect` sinaliza isso e a GUI faz o reset + releitura. Sem isso o sensor mantém o valor antigo até você trocar de estágio ou reconectar manualmente.
- Ainda não há hotplug.
- Ainda não há `config.toml`, perfis de exemplo nem editor de macros.
- O backup automático (`pre-apply`) grava o **estado atual lido**, não o plano.
- Ainda não há GUI. Recursos com evidência diferente de `ConfirmedLocal` devem aparecer desabilitados.

## Comandos

```sh
cargo build --offline
cargo test --offline
cargo run --offline -- --capabilities
```
