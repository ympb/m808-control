#!/usr/bin/env bash
# Instala a regra udev restrita do M808 Control.
# Motivo: /dev/hidraw* do mouse é root:root 0600 e o nó usbfs é root:root 0664.
# Sem esta regra, o usuário comum não consegue nem ler os feature reports.
# Risco: baixo — a regra só casa com VID/PID 04d9:fc5f e usa TAG+="uaccess".
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
src="$root/packaging/udev/99-m808-control.rules"
dst="/etc/udev/rules.d/99-m808-control.rules"

if [[ $EUID -ne 0 ]]; then
    echo "Este script precisa de sudo. Comando sugerido:"
    echo "  sudo $0"
    exit 1
fi

install -m 0644 -o root -g root "$src" "$dst"
udevadm control --reload-rules
# O trigger genérico por subsistema não reaplica MODE/GROUP em nós já existentes
# neste sistema; disparar "add" no próprio nó do mouse resolve.
for dev in /sys/bus/hid/devices/*04D9:FC5F*/hidraw/hidraw*; do
    [[ -e "$dev" ]] || continue
    udevadm trigger --action=add "$dev"
done
udevadm trigger --action=add --subsystem-match=usb

echo "Regra instalada: $dst"
echo "Verifique com: udevadm info --query=all --name=/dev/hidraw0 | grep -i tags"
