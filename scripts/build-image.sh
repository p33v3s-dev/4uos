#!/usr/bin/env bash
# Compila o bootloader e o kernel do 4UOS e gera a imagem FAT/EFI bootável.
#
# Uso: scripts/build-image.sh
# Resultado: build/4uos.img (disco FAT com EFI/BOOT/BOOTX64.EFI e
# EFI/BOOT/KERNEL.ELF dentro; o bootloader carrega o kernel de lá)
#
# Como funciona: o firmware UEFI procura um arquivo chamado
# EFI/BOOT/BOOTX64.EFI numa partição FAT. A gente cria um arquivo-imagem
# FAT vazio (mkfs.fat), cria as pastas EFI/BOOT dentro dele e copia o
# bootloader compilado para lá com as mtools, sem precisar montar nada.
set -euo pipefail

RAIZ="$(cd "$(dirname "$0")/.." && pwd)"
ALVO="x86_64-unknown-uefi"
EFI="$RAIZ/bootloader/target/$ALVO/release/bootloader.efi"
KERNEL="$RAIZ/kernel/target/x86_64-unknown-none/release/kernel"
IMAGEM="$RAIZ/build/4uos.img"

# Garante o Rust do rustup no PATH, mesmo em shell novo.
export PATH="$HOME/.cargo/bin:$PATH"

echo "==> Compilando o bootloader (Rust no_std, alvo $ALVO)"
(cd "$RAIZ/bootloader" && cargo build --release --target "$ALVO")

echo "==> Compilando o kernel (Rust no_std, alvo x86_64-unknown-none)"
# Chamado de dentro de kernel/: é lá que o cargo encontra o
# .cargo/config.toml com o script de ligação (linker.ld).
(cd "$RAIZ/kernel" && cargo build --release --target x86_64-unknown-none)

echo "==> Gerando a imagem FAT/EFI em build/4uos.img"
mkdir -p "$RAIZ/build"
rm -f "$IMAGEM"
# Tamanho da imagem FAT: 12 MiB. Bootloader (~4,2 MB, com a animação
# embutida) + kernel (~4,1 MB, com os mesmos assets) somam ~8,3 MB;
# 12 MiB deixa folga para crescer sem inchar a ISO da release, que
# carrega esta imagem dentro dela. Se um dia não couber, aumente
# TAMANHO_MIB aqui — o script avisa antes de gerar imagem quebrada.
# FAT16 (e não FAT32) porque o FAT32 exige volume bem maior para ser
# válido; neste tamanho o FAT16 é o formato certo e o UEFI lê normal.
TAMANHO_MIB=12
dd if=/dev/zero of="$IMAGEM" bs=1M count="$TAMANHO_MIB" status=none
# -s 1 = cluster de 1 setor (512 bytes): sem isso o mkfs.fat recusa
# criar FAT16 num volume tão pequeno.
mkfs.fat -F 16 -s 1 -n 4UOS "$IMAGEM" >/dev/null
mmd -i "$IMAGEM" ::/EFI
mmd -i "$IMAGEM" ::/EFI/BOOT
# Conferência de segurança: se um dia bootloader + kernel crescerem
# além da imagem, falhamos aqui com mensagem clara em vez de gerar
# imagem quebrada.
TAMANHO_TOTAL=$(( $(stat -c%s "$EFI") + $(stat -c%s "$KERNEL") ))
if [ "$TAMANHO_TOTAL" -gt $((TAMANHO_MIB * 1024 * 1024 - 512 * 1024)) ]; then
    echo "Erro: bootloader + kernel ($TAMANHO_TOTAL bytes) não cabem com folga em ${TAMANHO_MIB} MiB."
    echo "Aumente TAMANHO_MIB em scripts/build-image.sh."
    exit 1
fi
mcopy -i "$IMAGEM" "$EFI" ::/EFI/BOOT/BOOTX64.EFI
mcopy -i "$IMAGEM" "$KERNEL" ::/EFI/BOOT/KERNEL.ELF

echo "==> Pronto:"
mdir -i "$IMAGEM" -/ ::/
echo "Imagem: $IMAGEM"
echo "Para testar: scripts/run-qemu.sh"
