# Fase Zero — Relatório de ambiente

Data da inspeção: 2026-11-28 (session local). Todas as operações foram **somente leitura**.

## Sistema detectado

| Campo | Valor |
|---|---|
| Distribuição | CachyOS Linux (`ID=cachyos`, `ID_LIKE=arch`, rolling) |
| Kernel | `Linux cachyos-x8664 7.3.5-2-cachyos #1 SMP PREEMPT_DYNAMIC Fri, 20 Nov 2026 19:34:15 +0000 x86_64` |
| Arquitetura | `x86_64` |
| Sessão | `XDG_SESSION_TYPE=wayland` |
| Desktop | `XDG_CURRENT_DESKTOP=Hyprland`, `XDG_SESSION_DESKTOP=Hyprland` |
| Wayland | `WAYLAND_DISPLAY=wayland-1` |
| Compositor | Hyprland **0.57.2** (commit `11cbc6c577b84ffb1edf4df3fc5b6128c3ae6947`, tag v0.57.2) |
| Bibliotecas do compositor | Hyprgraphics 0.6.0, Hyprutils 0.14.4 (built 0.14.3), Hyprcursor 0.1.14, Hyprlang 0.6.8, Aquamarine 0.16.0 |
| Usuário | `barg` (não root); grupos: `barg sys network nopasswdlogin rfkill users video storage lp audio wheel` |

## Hardware

| Campo | Valor |
|---|---|
| CPU | 8 CPUs lógicas (online 0-7), escala ~95% no momento da leitura |
| GPU | Intel Corporation Alder Lake-UP3 GT1 [UHD Graphics] (rev 0c), PCI `00:02.0` |
| Memória | 7,4 GiB total; 4,2 GiB usados; 3,2 GiB disponíveis |
| Swap | 7,4 GiB total; ~10 MiB usados |

## Ferramentas disponíveis

| Ferramenta | Versão / estado |
|---|---|
| `rustc` | 1.100.0 (0ef1bc386 2026-11-09) — `~/.cargo/bin/rustc` |
| `cargo` | 1.100.0 (3acc79c0c 2026-11-05) |
| `git` | 2.56.1 |
| `gcc` | 16.2.1 20260810 |
| `clang` | 23.1.5 |
| `pkg-config` | disponível (`/usr/bin/pkg-config`) |
| `lsusb` / `usb-devices` | disponíveis |
| `udevadm`, `dmesg`, `journalctl` | disponíveis |
| `node` / `npm` | v26.13.1 / 11.20.0 |

## Bibliotecas disponíveis (via pkg-config)

| Biblioteca | Versão |
|---|---|
| `libusb-1.0` | 1.0.30 |
| `hidapi-hidraw` | 0.15.0 |
| `gtk4` | 4.24.1 |
| `libadwaita-1` | 1.10.0 |

## Ferramentas ausentes

| Ferramenta | Impacto |
|---|---|
| `cmake` | Não necessário se usarmos apenas Cargo; necessário apenas se reutilizarmos projetos C/C++ com CMake |
| `ninja` | Idem |
| Wireshark / USBPcap | Indisponível; captura de tráfego USB exigiria instalação e, no Linux, `usbmon` + permissões |
| `usbmon` (módulo/ferramenta) | Não confirmado como disponível; captura não foi tentada |

## Regras udev relacionadas

Nenhuma regra contendo `04d9` foi encontrada em `/etc/udev/rules.d/` ou `/usr/lib/udev/rules.d/`.

## Outros achados relevantes

- Existe um prefixo Wine em `~/.wine`, mas **nenhum** software Redragon/M808 foi encontrado nele.
- Existe o diretório `~/Projetos` com um projeto Rust unrelated (`Nuvio-Rust`); também não contém código do M808.
- Nenhum download com nome Redragon/M808 foi encontrado em `~/Downloads`.

## Problemas detectados

1. **Acesso USB insuficiente para escrita**: `/dev/bus/usb/001/002` é `crw-rw-r-- root:root` (o usuário `barg` pode ler, mas **não pode escrever**). `/dev/hidraw0..2` são `crw------- root:root`. Qualquer backend que precise de `SET_REPORT` falhará sem elevação de permissão.
2. `lsusb -v` não consegue ler os report descriptors como usuário comum — os dados foram obtidos de `/sys/bus/hid/devices/.../report_descriptor`, que é legível (`-r--r--r--`).
3. `dmesg`/`journalctl -k` não retornaram entradas recentes sobre o dispositivo (acesso restrito ou rotação). Isso **não** impede a identificação via sysfs.

## Recomendações

- **Não instalar nada nesta fase.** Não há dependência bloqueante para a pesquisa e para a ferramenta de diagnóstico somente leitura.
- Para a próxima etapa, se houver autorização: regra udev **restrita ao VID/PID `04d9:fc5f`** (com `TAG+="uaccess"`), sem `MODE="0666"`, sem grupo amplo e sem afetar outros Holtek.
- GTK4 4.24.1 + libadwaita 1.10.0 já disponíveis viabilizam a opção A (nativa GTK4/libadwaita) sem novas dependências de runtime web.
- Rust 1.100 + libusb 1.0.30 + hidapi 0.15.0 viabilizam backend em Rust sem compilers adicionais.
- Evitar Wireshark/usbmon neste momento: a captura exigiria root e módulo de kernel; há alternativa menos invasiva (leitura de feature reports via udev restrita).

## Comandos executados (todos somente leitura)

```
uname -a
cat /etc/os-release
echo "$XDG_SESSION_TYPE" "$XDG_CURRENT_DESKTOP" "$WAYLAND_DISPLAY" "$XDG_SESSION_DESKTOP"
whoami; groups
hyprctl version
free -h; lscpu; lspci
command -v ... (rustc cargo git gcc clang cmake ninja pkg-config lsusb usb-devices udevadm dmesg journalctl wireshark)
rustc --version; cargo --version; git --version; gcc --version; clang --version
pkg-config --modversion libusb-1.0 hidapi-hidraw gtk4 libadwaita-1
node --version; npm --version
lsusb; usb-devices; lsusb -v -d 04d9:fc5f
udevadm info --query=all --name=/dev/hidraw0 (e hidraw3)
stat / sysfs report_descriptor; xxd report_descriptor
ls -la /dev/hidraw* /dev/input /dev/bus/usb/001
find ~/.wine ~/Downloads ~/Projetos (busca por Redragon/M808)
```
