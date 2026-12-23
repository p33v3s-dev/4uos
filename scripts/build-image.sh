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
# Tamanho da imagem FAT: 6 MiB, o menor tamanho seguro hoje.
# Por quê tão pequeno? A ISO da release carrega esta imagem dentro dela, e
# ISO grande é ruim de baixar/publicar. O bootloader atual tem ~4,1 MB,
# então 6 MiB deixa ~1,9 MiB de folga (quase 50%) para crescer. Quando o
# kernel entrar e não couber mais, aumente TAMANHO_MIB aqui — o script
# avisa se o bootloader passar do tamanho da imagem.
# FAT16 (e não FAT32) porque o FAT32 exige volume bem maior para ser
# válido; em 6 MiB o FAT16 é o formato certo e o UEFI lê normalmente.
TAMANHO_MIB=6
dd if=/dev/zero of="$IMAGEM" bs=1M count="$TAMANHO_MIB" status=none
# -s 1 = cluster de 1 setor (512 bytes): sem isso o mkfs.fat recusa
# criar FAT16 num volume tão pequeno.
mkfs.fat -F 16 -s 1 -n 4UOS "$IMAGEM" >/dev/null
mmd -i "$IMAGEM" ::/EFI
mmd -i "$IMAGEM" ::/EFI/BOOT
# Conferência de segurança: se um dia o bootloader crescer além da
# imagem, falhamos aqui com mensagem clara em vez de gerar imagem quebrada.
TAMANHO_EFI=$(stat -c%s "$EFI")
if [ "$TAMANHO_EFI" -gt $((TAMANHO_MIB * 1024 * 1024 - 512 * 1024)) ]; then
    echo "Erro: bootloader ($TAMANHO_EFI bytes) não cabe com folga em ${TAMANHO_MIB} MiB."
    echo "Aumente TAMANHO_MIB em scripts/build-image.sh."
    exit 1
fi
mcopy -i "$IMAGEM" "$EFI" ::/EFI/BOOT/BOOTX64.EFI

echo "==> Pronto:"
mdir -i "$IMAGEM" -/ ::/
echo "Imagem: $IMAGEM"
echo "Para testar: scripts/run-qemu.sh"
