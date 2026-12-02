# M808 Control

Configurador nativo Linux para Redragon Storm M808 (em fase de pesquisa).

> **M808 Control é um projeto independente. Não é afiliado, patrocinado ou oficialmente associado à Redragon.**

Repositório: https://github.com/ympb/m808-control · Release: https://github.com/ympb/m808-control/releases

## Instalação rápida (CachyOS / Arch)

```bash
sudo pacman -U https://github.com/ympb/m808-control/releases/download/v0.1.5/m808-control-0.1.0-15-x86_64.pkg.tar.zst
```

Se a regra udev ainda não estiver instalada:

```bash
sudo /usr/share/m808-control/scripts/install-udev.sh
```

Remoção: `sudo pacman -Rns m808-control`.

## Status atual

| Fase | Estado |
|---|---|
| 0 — Inspeção do ambiente | **Concluída** |
| 1 — Identificação do hardware | **Concluída** (com ressalva de identidade comercial) |
| 2 — Pesquisa de projetos existentes | **Concluída** |
| 3 — Engenharia reversa / validação do protocolo | **Concluída (leitura)** — DPI/polling/RGB/botões lidos do mouse; verificação física pendente |
| 4 — Arquitetura | Definida: Rust + hidraw + GTK4/libadwaita (GUI ainda não iniciada) |
| 5 — Backend (fila + apply) | **Implementado** — 41 testes passando; escrita real bloqueada por padrão |
| 6 — GUI GTK4 (completa) | **Implementada** — DPI, RGB, botões, macros, perfis, escrita e verificação |
| 7 — Empacotamento e identidade | **Concluído** — pacote construído, instalado via pacman e testado no Hyprland |

**Nenhum pacote foi instalado.** Regra udev restrita instalada; sessão e comandos `f2` de leitura foram enviados ao mouse. **Nenhuma configuração foi escrita (`f3`/`f1`).**

## Ambiente-alvo

CachyOS (Arch Linux), Hyprland 0.57.2, Wayland, x86_64.

## Dispositivo detectado

- Barramento USB: `001`, dispositivo `002`, porta `1-2`
- VID/PID: `04d9:fc5f` (Holtek Semiconductor — "USB Gaming Mouse")
- bcdDevice: `0x0120`
- 3 interfaces HID; a interface 2 expõe uma página vendor-defined `0xffa0`
- Driver: `hid-generic`; nós `/dev/hidraw0..2`
- Permissões: `/dev/hidraw0..2` = `660 root:wheel` (regra udev restrita instalada; usuário tem acesso)

> O barramento USB não contém a string "M808". A identificação comercial vem do relato do usuário e da correspondência VID/PID com a entrada "M808-RGB" do projeto `mouse_m908`. A variante/firmware ainda **não** foi confirmada por evidência local.

## Documentação

- [Relatório técnico consolidado](docs/relatorio-tecnico-fases-0-1-2.md)
- [Fase Zero — ambiente](docs/00-fase-zero-ambiente.md)
- [Fase Um — hardware](docs/01-fase-um-hardware.md)
- [Fase Dois — pesquisa](docs/02-fase-dois-pesquisa.md)
- [Matriz de capacidades](docs/03-matriz-capacidades.md)
- [Proposta arquitetural](docs/04-decisao-arquitetural-proposta.md)
- [Validação da leitura](docs/05-validacao-leitura.md)
- [Configuração lida do mouse](docs/06-configuracao-lida.md)
- [Backend — módulos](docs/07-backend-modulos.md)
- [GUI — primeira fatia](docs/08-gui-primeira-fatia.md)
- [Empacotamento e identidade](docs/09-empacotamento.md)
- [Auditoria Macros e DPI](docs/10-auditoria-macros-dpi.md)
- [Evidências brutas](docs/evidencias/)

## Diagnóstico CLI

`tools/m808-control-diag/` — Rust, sem dependências externas, somente leitura.
Compila com `cargo build --release`; testes com `cargo test --release` (5/5 OK).

A regra udev restrita a `04d9:fc5f` está **instalada** (`/etc/udev/rules.d/99-m808-control.rules`, `GROUP="wheel", MODE="0660"`). Para remover: `sudo ./scripts/uninstall-udev.sh`.

O diagnóstico foi executado: a interface `0xffa0` responde a `GET_REPORT` com 8 bytes no formato Holtek/RDCfg. Com autorização, uma leitura controlada (`02 f5 00` → `02 f2 2c 00 01` → `02 f5 01`) confirmou o protocolo e leu o **perfil ativo = 1**. **Nenhuma configuração foi escrita.**

```sh
./tools/m808-control-diag/target/release/m808-control-diag --probe-sequence
# leitura autorizada do perfil ativo:
./tools/m808-control-diag/target/release/m808-control-diag --read-active-profile
```

Ver [validação da leitura](docs/05-validacao-leitura.md) e a seção 6.1/7 do [relatório consolidado](docs/relatorio-tecnico-fases-0-1-2.md).

## Backend

Crate na raiz (`m808_control`). Módulos: `error`, `validation`, `protocol`, `transport`, `detection`, `state`, `device`, `mock`, `persistence`, `capabilities`.

```sh
cargo build --offline
cargo test --offline          # 31 testes, 0 falhas
cargo run --offline -- --capabilities
cargo run -- --gui      # abre no Wayland; mouse só é lido ao clicar em Conectar
```

`DeviceManager::read_config()` lê perfil ativo, polling, 5 estágios DPI, RGB e botões com `f2`, sempre fechando a sessão.

`CommandQueue` serializa comandos (validação, timeout, retry, rate limit, cancelamento). `apply_plan()` compara estado real vs. desejado, gera um plano e **por padrão faz `dry_run` (zero envios)**. Escrita real exige `allow_write = true` + autorização e backup; mesmo assim o commit `f1` não é enviado e a confirmação só vem de releitura. **Nenhum `f3`/`f1` foi enviado ao mouse neste projeto.** Ver [backend](docs/07-backend-modulos.md).
