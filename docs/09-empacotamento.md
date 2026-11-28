# Empacotamento, instalação e identidade

## Identidade

Arte autoral em `assets/m808-control.svg` (fundo AMOLED `#08090B`, borda `#272B35`, monograma "M8" em gradiente `#8B5CF6 → #A78BFA`). PNGs derivados em `assets/icons/128x128/` e `assets/icons/256x256/` gerados com `rsvg-convert`.

**Não há logotipo da Redragon.** O nome do produto é usado apenas para indicar compatibilidade, com disclaimer no README e na página Settings da GUI:

> M808 Control é um projeto independente. Não é afiliado, patrocinado ou oficialmente associado à Redragon.

## Desktop entry

`packaging/desktop/m808-control.desktop`:

```ini
Exec=m808-control --gui
Icon=m808-control
Terminal=false
Categories=Utility;Settings;HardwareSettings;
StartupWMClass=m808-control
```

Sem variáveis X11, sem `xdotool`, sem dependência de KDE/GNOME — funciona em Wayland/Hyprland. `StartupNotify=true` e ícones SVG/PNG em `hicolor` cobrem HiDPI.

## Pacote Arch/CachyOS

`packaging/arch/PKGBUILD`:

- `pkgname=m808-control`, `pkgver=0.1.0`, `arch=('x86_64')`.
- `depends=('gtk4')`, `makedepends=('rust' 'cargo')`.
- Instala: binário em `/usr/bin`, `.desktop`, ícones SVG/PNG, LICENSE, README, e a regra udev **como referência** em `/usr/share/m808-control/udev/` (não em `/etc/udev/rules.d/`).

### Gerar e construir

```sh
cd ~/Projetos/m808-control
./scripts/create-source-tarball.sh
mkdir -p /tmp/m808-pkg
cp packaging/arch/PKGBUILD packaging/arch/m808-control-0.1.0.tar.gz /tmp/m808-pkg/
cd /tmp/m808-pkg
makepkg
```

Instalar com `sudo pacman -U m808-control-0.1.0-1-x86_64.pkg.tar.zst`.
Remover com `sudo pacman -Rns m808-control`.

## Permissões USB/HID

O pacote **não instala a regra udev automaticamente**. Depois de instalar o aplicativo:

```sh
sudo /usr/share/m808-control/scripts/install-udev.sh
/usr/share/m808-control/scripts/uninstall-udev.sh  # via sudo para remover
```

Regra instalada (restrita ao PID, sem `MODE="0666"`):

```text
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="04d9", ATTRS{idProduct}=="fc5f", GROUP="wheel", MODE="0660", TAG+="uaccess"
SUBSYSTEM=="usb", ATTR{idVendor}=="04d9", ATTR{idProduct}=="fc5f", GROUP="wheel", MODE="0660", TAG+="uaccess"
```

Motivo: neste CachyOS, `TAG+="uaccess"` sozinho não criou ACL; `GROUP="wheel"` foi necessário. `udevadm trigger` por subsistema não reaplicou permissões em nós já existentes — o script dispara `add` no próprio nó do mouse.

## Validação executada

- `./scripts/create-source-tarball.sh` → `packaging/arch/m808-control-0.1.0.tar.gz`.
- `makepkg --nodeps` em `/tmp/m808-pkg` → **construção concluída** (`m808-control-0.1.0-1-x86_64.pkg.tar.zst`, ~281 KiB).
  - `--nodeps` foi necessário apenas porque `rustc`/`cargo` vêm do rustup (`~/.cargo/bin`) e não são pacotes registrados no pacman neste sistema; as ferramentas existem e foram usadas normalmente.
- Conteúdo conferido: `/usr/bin/m808-control`, `.desktop`, ícones SVG + PNG 128/256, LICENSE, README, scripts udev e a regra em `/usr/share/m808-control/udev/`.
- `hyprctl clients` confirmou `class: com.m808control.M808Control`; `StartupWMClass` do `.desktop` foi ajustado para esse valor.
- `desktop-file-validate` inicialmente emitiu um *hint* por duas categorias principais; corrigido para `Settings;HardwareSettings;` e o pacote foi reconstruído/reinstalado. Validação final: **sem avisos**.
- **Instalação autorizada executada:** `sudo pacman -U m808-control-0.1.0-1-x86_64.pkg.tar.zst`. `pacman -Ql` confirmou todos os arquivos; `m808-control --version` e `--capabilities` OK.
- GUI instalada executada com `GDK_BACKEND=wayland m808-control --gui`: janela visível no Hyprland, `class: com.m808control.M808Control`, nenhum erro no stdout/stderr. Processo encerrado após o teste.
- Efeito colateral do sistema: os hooks do pacman criaram snapshots do snapper (`root: 174/175`, `176/177` e `178/179` nas três instalações/atualizações). Nenhuma regra udev foi instalada pelo pacote.
- Após a edição na GUI, o pacote foi reconstruído como **revisão 2** (`m808-control 0.1.0-2`) e reinstalado.
- Após o ajuste de layout (abaixo), reconstruído como **revisão 3** (`m808-control 0.1.0-3`) e reinstalado; `pacman -Q m808-control` confirmado.
- A regra Hyprland foi aplicada com autorização e backup em `/tmp/opencode/hyprland.lua.bak`. Teste final: `floating: 1`, `at: 153,51`, `size: 1060,700` em monitor `1366x768` — janela inteira visível. O tamanho inicial 1120×780 ficou fora da tela (`x=-550`), por isso foi reduzido para 1060×680 (o GTK impõe altura mínima de 700).

## Janela "cortada ao meio" no Hyprland

Não era bug de renderização: o Hyprland estava **ladrilhando** a janela em ~50% da largura (671 px de 1344 px) porque havia outra janela no workspace. A GUI agora:

- usa layout **2×2** no Dashboard em vez de 4 cards lado a lado;
- define `size_request(1000, 700)` na raiz e tamanhos mínimos no `ScrolledWindow`;
- faz `stack`/`content` expandirem horizontal e verticalmente.

Para que a janela abra **flutuando e centralizada**, há uma regra opcional em `packaging/hyprland/30-m808-control.conf` (sintaxe Lua, específica para a classe `com.m808control.M808Control`). **Ela não foi aplicada** — modificar a config do Hyprland exige autorização explícita. Aplicação manual:

```sh
cat ~/.config/hypr/hyprland.lua > /tmp/hyprland.lua.bak   # backup
cat packaging/hyprland/30-m808-control.conf >> ~/.config/hypr/hyprland.lua
hyprctl reload
```

Para desfazer: restaurar o backup e `hyprctl reload`.
- Para desinstalar: `sudo pacman -Rns m808-control`.

## Desenvolvimento local

```sh
cd ~/Projetos/m808-control
cargo build
cargo test --offline
cargo run -- --gui
```

## AppImage

Não implementado. Requisitos já atendidos para considerá-lo no futuro: Wayland/HiDPI, acesso HID independente do compositor e regra udev fora do AppImage. Ainda faltam testes de runtime empacotado.
