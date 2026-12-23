#!/usr/bin/env bash
# Roda a imagem do 4UOS no QEMU com firmware UEFI (OVMF), sem janela.
#
# Uso: scripts/run-qemu.sh [segundos] [screenshot.png]
# Padrão: espera 8 segundos, salva docs/entregas/v0.1.0/tela-inicial.png e encerra.
#
# Como funciona: o QEMU emula um PC; o OVMF é o firmware UEFI desse PC.
# A imagem FAT entra como disco, o firmware acha EFI/BOOT/BOOTX64.EFI e
# executa o nosso bootloader. O screenshot vem do monitor do QEMU
# (comando screendump), que fotografa a tela emulada.
set -euo pipefail

RAIZ="$(cd "$(dirname "$0")/.." && pwd)"
ESPERA="${1:-8}"
SCREENSHOT="${2:-$RAIZ/docs/entregas/v0.1.0/tela-inicial.png}"
IMAGEM="$RAIZ/build/4uos.img"
OVMF_CODE="/usr/share/OVMF/OVMF_CODE_4M.fd"
OVMF_VARS="/usr/share/OVMF/OVMF_VARS_4M.fd"
[ -f "$OVMF_CODE" ] || OVMF_CODE="/usr/share/OVMF/OVMF_CODE.fd"
[ -f "$OVMF_VARS" ] || OVMF_VARS="/usr/share/OVMF/OVMF_VARS.fd"

[ -f "$IMAGEM" ] || { echo "Imagem não encontrada. Rode antes: scripts/build-image.sh"; exit 1; }

# Cópia gravável das variáveis do firmware (a original é só leitura).
VARS_TMP="$(mktemp /tmp/4uos-ovmf-vars.XXXXXX.fd)"
MONITOR="$(mktemp -u /tmp/4uos-monitor.XXXXXX.sock)"
cp "$OVMF_VARS" "$VARS_TMP"
trap 'rm -f "$VARS_TMP" "$MONITOR"' EXIT

qemu-system-x86_64 \
    -machine q35 \
    -m 256M \
    -drive if=pflash,format=raw,readonly=on,file="$OVMF_CODE" \
    -drive if=pflash,format=raw,file="$VARS_TMP" \
    -drive format=raw,file="$IMAGEM" \
    -display none \
    -monitor "unix:$MONITOR,server,nowait" \
    -serial none &
QEMU_PID=$!

# Espera o bootloader desenhar, fotografa a tela e encerra o QEMU.
sleep "$ESPERA"
python3 - "$MONITOR" "$SCREENSHOT" <<'PY'
import socket, sys, time
monitor, screenshot = sys.argv[1], sys.argv[2]
s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
s.connect(monitor)
s.recv(4096)
s.sendall(f"screendump {screenshot}\n".encode())
time.sleep(1)
s.sendall(b"quit\n")
time.sleep(0.5)
s.close()
PY
wait "$QEMU_PID" 2>/dev/null || true

# O screendump do QEMU grava PPM, mesmo com nome .png. Converte para PNG
# de verdade quando o Python com Pillow está disponível.
if python3 -c "import PIL" 2>/dev/null; then
    python3 - "$SCREENSHOT" <<'PY'
import sys
from PIL import Image
caminho = sys.argv[1]
Image.open(caminho).save(caminho + ".tmp.png")
import os
os.replace(caminho + ".tmp.png", caminho)
PY
fi

echo "Screenshot salvo em: $SCREENSHOT"
