#!/usr/bin/env bash
# Remove apenas a regra do M808 Control. Não altera outras regras.
set -euo pipefail

dst="/etc/udev/rules.d/99-m808-control.rules"

if [[ $EUID -ne 0 ]]; then
    echo "Este script precisa de sudo. Comando sugerido:"
    echo "  sudo $0"
    exit 1
fi

if [[ -f "$dst" ]]; then
    rm -f "$dst"
    udevadm control --reload-rules
    udevadm trigger --action=add --subsystem-match=hidraw
    udevadm trigger --action=add --subsystem-match=usb
    echo "Regra removida: $dst"
else
    echo "Regra não estava instalada: $dst"
fi
