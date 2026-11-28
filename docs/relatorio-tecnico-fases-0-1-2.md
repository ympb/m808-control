# Relatório técnico consolidado — Fases 0, 1 e 2

**Projeto:** M808 Control · **Data:** 2026-11-28 · **Ambiente:** CachyOS + Hyprland + Wayland · **Usuário:** `barg` (não root)

> **M808 Control é um projeto independente. Não é afiliado, patrocinado ou oficialmente associado à Redragon.**

## 0. Resumo executivo

- Sistema confirmado: **CachyOS rolling**, kernel **7.3.5-2-cachyos**, **Hyprland 0.57.2**, **Wayland** (`wayland-1`), x86_64.
- Mouse detectado: **Holtek `04d9:fc5f`**, "USB Gaming Mouse", `bcdDevice 0x0120`, em `Bus 001 Device 002` / porta `1-2`.
- Correspondência com M808: o projeto `mouse_m908` lista explicitamente **M808-RGB = `04d9:fc5f`**, mas com classificação **"generic"** (sem código específico, sem testes, risco aumentado). O `Dragonize` cobre a faixa `04d9:fc2a..fc75` via engenharia reversa do driver universal RDCfg.exe, porém confirma hardware apenas em M801/M711.
- **Nenhuma capacidade (DPI, RGB, polling, botões, macros) foi confirmada neste exemplar.** Toda a funcionalidade está classificada como hipótese fundamentada até leitura real.
- **Bloqueio prático:** o usuário não tem permissão de escrita no dispositivo (`hidraw 0600`, usbfs `0664`). Nenhum comando foi enviado.
- Ferramentas de desenvolvimento já disponíveis: Rust 1.100, Cargo, Git 2.56, GCC 16.2, Clang 23.1, libusb 1.0.30, hidapi 0.15.0, GTK4 4.24.1, libadwaita 1.10.0. **Nada precisa ser instalado para a próxima etapa.**
- Estratégia proposta: **combinar projetos existentes** — protocolo/ideias de `Dragonize` + `mouse_m908`, backend Rust/hidraw, GUI GTK4/libadwaita própria. Aguardando aprovação.

---

## 1. Fase Zero — Ambiente

### Sistema detectado

| Item | Valor |
|---|---|
| Distribuição | CachyOS Linux (`ID=cachyos`, `ID_LIKE=arch`), rolling |
| Kernel | `Linux cachyos-x8664 7.3.5-2-cachyos #1 SMP PREEMPT_DYNAMIC Fri, 20 Nov 2026 19:34:15 +0000 x86_64` |
| Arquitetura | x86_64 |
| Sessão Wayland | `XDG_SESSION_TYPE=wayland`, `WAYLAND_DISPLAY=wayland-1` |
| Desktop | `XDG_CURRENT_DESKTOP=Hyprland`, `XDG_SESSION_DESKTOP=Hyprland` |
| Hyprland | 0.57.2, commit `11cbc6c577b84ffb1edf4df3fc5b6128c3ae6947`, tag v0.57.2 |
| GPU | Intel Alder Lake-UP3 GT1 [UHD Graphics] (rev 0c) |
| CPU / Memória | 8 CPUs lógicas; 7,4 GiB RAM (3,2 GiB disponíveis), 7,4 GiB swap |
| Usuário | `barg` (grupos: sys, network, rfkill, users, video, storage, lp, audio, wheel, ...) |

### Ferramentas disponíveis

`rustc 1.100.0`, `cargo 1.100.0`, `git 2.56.1`, `gcc 16.2.1`, `clang 23.1.5`, `pkg-config`, `lsusb`, `usb-devices`, `udevadm`, `dmesg`, `journalctl`, `node v26.13.1`, `npm 11.20.0`.

### Bibliotecas disponíveis

`libusb-1.0 = 1.0.30` · `hidapi-hidraw = 0.15.0` · `gtk4 = 4.24.1` · `libadwaita-1 = 1.10.0`.

### Ferramentas ausentes

`cmake`, `ninja`, Wireshark/USBPcap, ferramenta `usbmon`. Nenhuma é bloqueante neste momento.

### Dependências necessárias

Nenhuma instalação pendente. Rust + libusb + hidapi + GTK4/libadwaita cobrem a stack proposta.

### Problemas detectados

1. Permissão de escrita USB/HID negada ao usuário comum.
2. `lsusb -v` não lê report descriptors como usuário; contornado via sysfs.
3. `dmesg`/`journalctl -k` sem entradas úteis sobre o dispositivo (sem impacto).
4. Nenhuma regra udev contendo `04d9` existe no sistema.

### Recomendações

- Não instalar pacotes agora; não executar GUI como root; não criar regra udev sem autorização.
- Quando autorizado: regra restrita a `04d9:fc5f` com `TAG+="uaccess"` (hidraw + usb), sem `MODE="0666"`.
- GTK4/libadwaita é a opção de GUI mais natural no CachyOS e evita runtime web.

---

## 2. Fase Um — Hardware

### Identidade

| Campo | Valor |
|---|---|
| Modelo comercial | Redragon Storm M808 (**por relato do usuário**; USB não contém "M808") |
| Produto USB | `USB Gaming Mouse` |
| Fabricante USB | string vazia; "Holtek Semiconductor" vem da base de dados USB |
| VID | `0x04D9` |
| PID | `0xFC5F` |
| Revisão | `bcdDevice = 0x0120` (**não é firmware**) |
| Serial | inexistente (`iSerial = 0`) |
| Firmware | desconhecido; nenhuma interface de versão identificada |
| Caminho USB | `pci0000:00/0000:00:14.0/usb1/1-2` — Bus 001, Device 002 |
| Velocidade | Full Speed (12 Mbps), USB 2.00, bus-powered, 100 mA, Remote Wakeup |
| Interfaces | 3: IF0 boot mouse, IF1 boot keyboard, IF2 vendor-defined `0xFFA0` |
| Endpoints | `0x81` IN/Int/8B/1ms, `0x82` IN/Int/8B/2ms, `0x83` IN/Int/8B/4ms — **nenhum OUT** |
| Report IDs (IF2) | `0x01` IN; `0x02`,`0x03`,`0x04`,`0x05`,`0x06` Feature; `0x07`,`0x08` IN |
| Interface de configuração | IF2 (`0xFFA0`) |
| Permissões | NEGADAS para escrita: `/dev/hidraw0..2` root:root `0600`; usbfs root:root `0664` |
| Driver | `hid-generic` nas 3 interfaces |
| Estado de comunicação | **Nenhum comando enviado** — somente leitura de descritores |
| Capacidades | não confirmadas localmente |
| Campos desconhecidos | semântica dos bytes de configuração, sensor, DPI real, nº de botões, efeitos, onboard memory |

### Achado técnico central

A interface 2 declara **feature reports** de 15, 63, 255, 1023 e 2047 bytes de payload (16, 64, 256, 1024, 2048 bytes no ar incluindo o Report ID). Isso é compatível com os dois protocolos encontrados na pesquisa:

- `mouse_m908`: `SET_REPORT (0x21/0x09)` com `wValue 0x0302`/`0x0303`, `wIndex 0x0002`.
- `Dragonize`: comandos `02 f5` (sessão), `ID f2` (read), `ID f3` (write), `02 f1 02 MASK` (commit).

Ou seja: há um **canal de configuração claramente identificado**, mas a semântica ainda precisa ser validada neste PID.

---

## 3. Fase Dois — Pesquisa

| Projeto | Licença | Ling./Transporte | M808 (`fc5f`) | Classificação |
|---|---|---|---|---|
| `dokutan/mouse_m908` | GPL-3.0 | C++ / libusb | Sim, **generic**, não testado | Parcialmente confirmado (família) |
| `vitormoreiradesenvolvedor/dragonize` | AGPL-3.0 | Rust / hidraw / egui | Coberto pela faixa RDCfg, não testado | Experimental |
| `ernesto-elsaesser/usb-mouse-config` | — | Python / pyusb | Sim, não testado | Não testado |
| GUIs: `m908-gui`, `mouse-config-gui`, "Mouse Configurator" | — | herdam mouse_m908 | indireto | Não avaliado |
| `libratbag` / `Piper` | GPL | C / GTK | sem evidência | Desconhecido |
| Salamandra (histórico) | — | — | sem evidência recente | Desconhecido |

**O que já existe:** protocolo da família Holtek/RDCfg documentado; tabelas de DPI, keycodes, polling, efeitos e layout de memória; implementações em Rust e C++; GUIs de terceiros.

**O que falta:** validação no exemplar `04d9:fc5f bcdDevice 0x0120`; identificação do sensor e do conjunto real de recursos; solução de permissões; aplicativo próprio com estado confiável.

**Decisão arquitetural proposta (Opção 5):** reutilizar protocolo e idéias sem copiar código; backend Rust + hidraw (com libusb como fallback); GUI GTK4/libadwaita; sem fork, sem Wine, sem protocolo inventado.

---

## 4. Matriz de capacidades — situação atual

**Confirmado localmente:** identidade USB, 3 interfaces HID, página vendor `0xffa0`, feature reports, permissões, driver.

**Hipótese fundamentada (não confirmada no M808):** troca de perfil, 5 perfis onboard, DPI, polling, RGB/efeitos, remapeamento, macros, memória onboard.

**Desconhecido:** firmware, serial real, sensor, número de botões, modos de luz específicos.

**Fora do escopo:** firmware, automação por aplicativo, telemetria, execução de comandos de shell em macros.

A GUI inicial deve exibir recursos não validados como **desabilitados e etiquetados "não confirmado para este dispositivo"**.

---

## 5. Entregas desta etapa

### Arquivos criados

```text
/home/barg/Projetos/m808-control/
├── README.md
├── packaging/udev/99-m808-control.rules
├── scripts/
│   ├── install-udev.sh
│   └── uninstall-udev.sh
├── tools/m808-control-diag/
│   ├── Cargo.toml
│   ├── README.md
│   └── src/main.rs
└── docs/
    ├── relatorio-tecnico-fases-0-1-2.md   (este arquivo)
    ├── 00-fase-zero-ambiente.md
    ├── 01-fase-um-hardware.md
    ├── 02-fase-dois-pesquisa.md
    ├── 03-matriz-capacidades.md
    ├── 04-decisao-arquitetural-proposta.md
    ├── 05-validacao-leitura.md
    └── evidencias/
        ├── report-descriptors.md
        ├── usb-descriptor.md
        ├── diag-initial.txt
        └── diag-initial.json
```

### Arquivos alterados

Fases 0–2: nenhum. Posteriormente, com autorização: criado `/etc/udev/rules.d/99-m808-control.rules` (regra restrita; removível com `sudo ./scripts/uninstall-udev.sh`). Nenhuma outra configuração do sistema foi alterada.

### Dependências instaladas

**Nenhuma.**

### Comandos executados

Todos somente leitura: `uname -a`, `cat /etc/os-release`, variáveis `XDG_*`/`WAYLAND_DISPLAY`, `whoami`, `groups`, `hyprctl version`, `free -h`, `lscpu`, `lspci`, `command -v ...`, versões de rustc/cargo/git/gcc/clang, `pkg-config --modversion ...`, `node/npm --version`, `lsusb`, `usb-devices`, `lsusb -v -d 04d9:fc5f`, `udevadm info`, `stat`, `xxd` em sysfs, `ls -la /dev/hidraw* /dev/input /dev/bus/usb/001`, `find` em `~/.wine`, `~/Downloads`, `~/Projetos`. Pesquisas web e leitura remota de repositórios via GitHub API/raw.

### Testes

Nas Fases 0–2: observação passiva (descritores e permissões), sem compilação e sem ioctls. Posteriormente (seção 6.1): `cargo test --release` (5/5), `cargo build --release`, execução real de `GET_REPORT` — **ainda nenhum `SET_REPORT`**.

### Resultados

Diagnóstico completo do ambiente e do dispositivo; pesquisa de 5 projetos relevantes; hipótese de protocolo fundamentada em duas implementações independentes; bloqueio de permissão identificado.

### Problemas e limitações

- Identidade comercial do mouse não provada pelo barramento.
- Nenhuma capacidade funcional (DPI/RGB/polling/botões/macros) confirmada no dispositivo real — apenas o canal de comunicação e o formato da resposta.
- Sem acesso de escrita; sem permissão para criar regra udev nesta fase.
- Captura USB com software Windows não foi tentada (exigiria instalação/root; nenhum software Redragon encontrado no prefixo Wine local).
- `mouse_m908` descontinuado; `Dragonize` não testado no M808; divergência entre tabelas de efeitos dos dois projetos.

---

## 6. Roadmap ajustado à realidade descoberta

| Fase | Status | Observação |
|---|---|---|
| 1 — Pesquisa / identificação | **Concluída** | Relatório atual |
| 2 — Validação do protocolo (leitura) | **Em andamento** | Canal e formato de resposta confirmados; configuração real ainda não lida |
| 3 — Ferramenta de diagnóstico CLI | **Concluída (somente leitura)** | 5 testes OK; exporta TXT/JSON; `GET_REPORT` validado |
| 4 — Backend + estado + fila segura | A iniciar após validação | DPI/polling/RGB/botões/macros conforme capacidades reais |
| 5 — GUI GTK4/libadwaita | Após backend | Componentes AMOLED, dashboard, device, DPI, lighting… |
| 6 — Persistência / perfis / backup | Após GUI básica | `~/.config/m808-control/` |
| 7 — Segurança / udev / logs | Contínua | Regra restrita, sem root |
| 8 — Testes (unit/mock/hardware/regression) | Contínua | Mock antes de hardware |
| 9 — Empacotamento (PKGBUILD, .desktop, ícone) | Final | AUR opcional |
| 10 — Release | Final | Documentação e changelog |

---

## 6.1 Atualização — regra udev e diagnóstico executados (autorizado)

O usuário autorizou a criação da regra e forneceu a senha para `sudo`. Nesta sessão:

- **Regra instalada:** `/etc/udev/rules.d/99-m808-control.rules` — apenas `04d9:fc5f`, subsistemas `hidraw` e `usb`, `GROUP="wheel", MODE="0660", TAG+="uaccess"`; **sem `MODE="0666"`**.
  - `TAG+="uaccess"` sozinho não criou ACL neste CachyOS; `GROUP="wheel"` foi necessário (o usuário já pertence a `wheel`).
  - `udevadm trigger` por subsistema não reaplicou permissões em nós existentes; o script foi corrigido para disparar `add` no próprio nó.
  - Estado atual: `/dev/hidraw0..2` = `660 root:wheel`, acesso de leitura/escrita concedido ao usuário.
- **Scripts:** `scripts/install-udev.sh` e `scripts/uninstall-udev.sh` (executáveis).
- **CLI implementado e compilado:** `tools/m808-control-diag/` (Rust, zero dependências externas, `cargo build --release` OK).
- **Testes:** `cargo test --release` → **5 passed, 0 failed**.
- **Leitura real executada** (`--probe-sequence`): descritor de 106 bytes da interface `0xffa0` lido do sysfs (o ioctl `HIDIOCGRDESC` retorna `size=0` neste kernel); feature reports IDs `0x02`–`0x06` declarados; todas as respostas `GET_REPORT` vieram com 8 bytes no formato `ID 08 LO HI LEN 00 fa fa`, com `LO` avançando de 8 em 8.
- **Nenhum `SET_REPORT` foi enviado.** Nenhuma configuração foi lida ou alterada.

Detalhes completos: `docs/05-validacao-leitura.md`, `docs/evidencias/diag-initial.{txt,json}`.

## 7. Protocolo confirmado e próxima etapa

### Leitura realizada (autorizada em 2026-11-28)

- Backup salvo em `~/.config/m808-control/backups/pre-f2-1795872599.json`.
- Sessão aberta (`02 f5 00`), **um** `f2` de leitura (`02 f2 2c 00 01`), sessão fechada (`02 f5 01`).
- Resposta: `02 08 2c 60 01 00 fa fa 00` — cabeçalho validado byte a byte; dado lido = `0x00`.
- **Perfil ativo confirmado: perfil 1.** Protocolo de leitura `f2` **confirmado neste exemplar**.
- Nenhuma configuração foi escrita. Detalhes em `docs/05-validacao-leitura.md` e `docs/evidencias/read-active-profile.{txt,json}`.

### Leitura ampliada realizada (autorizada em 2026-11-28)

- Novo backup: `~/.config/m808-control/backups/pre-f2-1795872806.json`.
- Sessão aberta/fechada com sucesso; apenas `f2`, **nenhum `f3`/`f1`**.
- Valores lidos e interpretados:
  - `0x32 = 01` → polling **gravado** em 1000 Hz (não medido o funcionamento real);
  - estágio DPI ativo `0x00` → estágio 1;
  - 5 estágios DPI: **1200 / 800 / 1400 / 1600 / 800 CPI** (códigos corroborados por duas tabelas independentes);
  - iluminação: `#ff0000`, modo/variante `01 08`, brilho 3 (nome do efeito divergente entre projetos);
  - botões: 9 slots reconhecidos (esquerdo, direito, avançar, voltar, DPI±, luz, perfil), slot 3 com código não reconhecido, 2 slots vazios.
- Detalhes: `docs/06-configuracao-lida.md` e `docs/evidencias/read-config.{txt,json}`.

### Próxima etapa proposta — verificação física e backend

**Objetivo:** separar "valor gravado" de "comportamento real" e iniciar o código do configurador.

1. Verificação física não invasiva: observar o DPI real movendo o cursor em superfície conhecida e/ou confirmar visualmente o efeito RGB — sem escrever nada.
2. Investigar o slot 3 de botão (`01 04 04 02`) antes de habilitar remapeamento.
3. Iniciar o backend Rust com: modelo de estado (real/enviado/confirmado/pendente/desconhecido), fila serial de comandos, validação e persistência em `~/.config/m808-control/`.
4. Somente após isso, considerar uma escrita mínima e reversível — com autorização separada e backup.

**Pergunta ao usuário:** autoriza seguir com a verificação física e iniciar o backend, mantendo a GUI desabilitada para funções ainda não confirmadas?
