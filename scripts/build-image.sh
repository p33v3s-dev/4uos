#!/usr/bin/env bash
# Compila o bootloader do 4UOS e gera a imagem FAT/EFI bootável.
#
# Uso: scripts/build-image.sh
# Resultado: build/4uos.img (disco FAT com EFI/BOOT/BOOTX64.EFI dentro)
#
# Como funciona: o firmware UEFI procura um arquivo chamado
# EFI/BOOT/BOOTX64.EFI numa partição FAT. A gente cria um arquivo-imagem
# FAT vazio (mkfs.fat), cria as pastas EFI/BOOT dentro dele e copia o
# bootloader compilado para lá com as mtools, sem precisar montar nada.
set -euo pipefail

RAIZ="$(cd "$(dirname "$0")/.." && pwd)"
ALVO="x86_64-unknown-uefi"
EFI="$RAIZ/bootloader/target/$ALVO/release/bootloader.efi"
IMAGEM="$RAIZ/build/4uos.img"

# Garante o Rust do rustup no PATH, mesmo em shell novo.
export PATH="$HOME/.cargo/bin:$PATH"

echo "==> Compilando o bootloader (Rust no_std, alvo $ALVO)"
(cd "$RAIZ/bootloader" && cargo build --release --target "$ALVO")

echo "==> Gerando a imagem FAT/EFI em build/4uos.img"
mkdir -p "$RAIZ/build"
rm -f "$IMAGEM"
# 64 MiB: espaço de sobra para o bootloader e, nas próximas entregas, o kernel.
dd if=/dev/zero of="$IMAGEM" bs=1M count=64 status=none
mkfs.fat -F 32 -n 4UOS "$IMAGEM" >/dev/null
mmd -i "$IMAGEM" ::/EFI
mmd -i "$IMAGEM" ::/EFI/BOOT
mcopy -i "$IMAGEM" "$EFI" ::/EFI/BOOT/BOOTX64.EFI

echo "==> Pronto:"
mdir -i "$IMAGEM" -/ ::/
echo "Imagem: $IMAGEM"
echo "Para testar: scripts/run-qemu.sh"
