#!/usr/bin/env bash
# Gera a ISO bootável do 4UOS para testar em casa, numa máquina virtual.
#
# Uso: scripts/gerar-iso.sh [versão]
# Exemplo: scripts/gerar-iso.sh v0.1.1
# Resultado: build/4uos-<versão>.iso  (+ build/4uos-<versão>.iso.sha256)
#
# Regra do projeto: TODA release do 4UOS tem que ter uma ISO anexada,
# para o criador baixar e testar em casa. Este script é quem gera essa ISO.
#
# O que é uma ISO bootável UEFI, em português claro:
# - ISO é a imagem de um CD/DVD: um único arquivo que a máquina virtual
#   (VirtualBox, VMware, QEMU) enxerga como se fosse um disco óptico
#   inserido no drive.
# - Para um CD dar boot em UEFI, ele usa um padrão chamado El Torito:
#   dentro da ISO vai uma "imagem de boot EFI", que é uma pequena imagem
#   FAT contendo EFI/BOOT/BOOTX64.EFI — exatamente o nosso bootloader.
# - O firmware UEFI da VM lê o El Torito, monta essa imagem FAT, acha o
#   BOOTX64.EFI e executa. É o mesmo caminho de um pendrive bootável,
#   só que vindo do CD virtual.
#
# Como este script funciona, passo a passo:
# 1. Reutiliza scripts/build-image.sh, que compila o bootloader em Rust
#    e gera build/4uos.img (imagem FAT com EFI/BOOT/BOOTX64.EFI).
# 2. Monta uma pasta temporária de staging só com
#    EFI/BOOT/efiboot.img (a imagem FAT que o El Torito aponta).
#    Não colocamos uma segunda cópia visível do BOOTX64.EFI: ela
#    dobraria o tamanho da ISO sem servir para o boot, e ISO enxuta
#    é regra do projeto (baixar/publicar fácil, só na release).
# 3. Chama o xorriso para empacotar tudo numa ISO9660 bootável UEFI.
# 4. Calcula o SHA256 da ISO, para conferir se o download chegou íntegro.
set -euo pipefail

RAIZ="$(cd "$(dirname "$0")/.." && pwd)"
VERSAO="${1:-v0.1.1}"
ISO="$RAIZ/build/4uos-$VERSAO.iso"
IMAGEM_FAT="$RAIZ/build/4uos.img"
EFI="$RAIZ/bootloader/target/x86_64-unknown-uefi/release/bootloader.efi"

# O xorriso é a ferramenta que monta a ISO. Se faltar, avisa como instalar
# em vez de falhar com uma mensagem críptica.
if ! command -v xorriso >/dev/null 2>&1; then
    echo "Erro: xorriso não encontrado. Instale com: sudo apt-get install -y xorriso"
    exit 1
fi

echo "==> Passo 1: compilando o bootloader e gerando a imagem FAT/EFI"
"$RAIZ/scripts/build-image.sh"

echo "==> Passo 2: montando a estrutura da ISO (staging temporário)"
STAGING="$(mktemp -d /tmp/4uos-iso-staging.XXXXXX)"
trap 'rm -rf "$STAGING"' EXIT
mkdir -p "$STAGING/EFI/BOOT"
# A imagem FAT gerada no passo 1 vira a imagem de boot El Torito:
# é dela que o firmware UEFI realmente executa o bootloader.
cp "$IMAGEM_FAT" "$STAGING/EFI/BOOT/efiboot.img"

echo "==> Passo 3: empacotando a ISO bootável UEFI com xorriso"
rm -f "$ISO"
# Explicando as opções do xorriso:
# -as mkisofs            usa a sintaxe clássica do mkisofs
# -iso-level 3           permite arquivos grandes dentro da ISO
# -full-iso9660-filenames nomes longos, sem truncar para 8.3
# -volid "4UOS"          nome do volume que aparece na VM
# -eltorito-alt-boot     declara uma entrada de boot alternativa (UEFI)
# -e EFI/BOOT/efiboot.img a imagem FAT de boot que o firmware vai montar
# -no-emul-boot          sem emulação de disquete: o firmware executa a
#                        imagem EFI diretamente, como manda o padrão UEFI
xorriso -as mkisofs \
    -iso-level 3 \
    -full-iso9660-filenames \
    -volid "4UOS" \
    -eltorito-alt-boot \
    -e EFI/BOOT/efiboot.img \
    -no-emul-boot \
    -o "$ISO" \
    "$STAGING"

echo "==> Passo 4: calculando o SHA256 (impressão digital da ISO)"
(cd "$RAIZ/build" && sha256sum "4uos-$VERSAO.iso" | tee "4uos-$VERSAO.iso.sha256")

echo "==> Pronto:"
ls -lh "$ISO"
echo "ISO: $ISO"
echo "Para testar: crie uma VM UEFI e anexe a ISO como CD/DVD (docs/como-testar.md)."
