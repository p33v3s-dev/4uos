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
#
# Quem chama: quem publica a release (a ISO vai como asset da release
# no GitHub, nunca dentro do repositório). O que entrega: a ISO e o
# arquivo .sha256 ao lado, para quem baixar conferir a integridade.
# Este script NÃO compila nada por conta própria: ele reutiliza o
# build-image.sh, para a ISO conter exatamente a mesma imagem FAT que
# o teste no QEMU usa — uma fonte só da verdade, sem caminho paralelo
# que possa divergir.
# Mesmo cinto de segurança dos scripts do projeto: -e para no primeiro
# erro, -u pega variável não definida, pipefail faz falha no meio de
# um encanamento contar como falha do todo. Sem isso, um xorriso que
# falhasse poderia deixar uma ISO velha no lugar, com cara de nova.
set -euo pipefail

# RAIZ: pasta do projeto, a partir de onde este script mora (funciona
# chamado de qualquer pasta). VERSAO é o primeiro argumento, com
# padrão se ninguém passar nada: ${1:-v0.1.1} significa "use $1; se
# estiver vazio ou ausente, use v0.1.1". A versão só entra no NOME do
# arquivo da ISO; quem publica passa a versão da release para o nome
# bater com a tag.
RAIZ="$(cd "$(dirname "$0")/.." && pwd)"
VERSAO="${1:-v0.1.1}"
ISO="$RAIZ/build/4uos-$VERSAO.iso"
IMAGEM_FAT="$RAIZ/build/4uos.img"
EFI="$RAIZ/bootloader/target/x86_64-unknown-uefi/release/bootloader.efi"
# (EFI fica registrado como referência de onde o binário mora; quem o
# coloca dentro da imagem FAT é o build-image.sh, então este script
# não usa a variável diretamente.)

# O xorriso é a ferramenta que monta a ISO. Se faltar, avisa como instalar
# em vez de falhar com uma mensagem críptica.
# Conferir a ferramenta ANTES de compilar tudo: descobrir que falta o
# xorriso só no passo 3 desperdiçaria a compilação inteira.
# `command -v` pergunta ao shell onde um comando mora; >/dev/null 2>&1
# cala a resposta e o erro, porque só queremos saber se existe.
if ! command -v xorriso >/dev/null 2>&1; then
    echo "Erro: xorriso não encontrado. Instale com: sudo apt-get install -y xorriso"
    exit 1
fi

echo "==> Passo 1: compilando o bootloader e gerando a imagem FAT/EFI"
"$RAIZ/scripts/build-image.sh"

echo "==> Passo 2: montando a estrutura da ISO (staging temporário)"
# Staging é a pasta temporária que vira o conteúdo da ISO: montamos a
# árvore de arquivos nela e o xorriso empacota a pasta inteira.
# mktemp -d cria a pasta com nome único e imprevisível em /tmp (não
# colide com outra execução nem com arquivo de ninguém). O trap
# registra uma limpeza automática: quando o script terminar — com
# sucesso OU com erro — a pasta temporária é apagada. Sem o trap, cada
# execução deixaria lixo em /tmp, e uma execução que falhasse no meio
# deixaria uma árvore incompleta que poderia ser confundida depois.
STAGING="$(mktemp -d /tmp/4uos-iso-staging.XXXXXX)"
trap 'rm -rf "$STAGING"' EXIT
mkdir -p "$STAGING/EFI/BOOT"
# A imagem FAT gerada no passo 1 vira a imagem de boot El Torito:
# é dela que o firmware UEFI realmente executa o bootloader.
cp "$IMAGEM_FAT" "$STAGING/EFI/BOOT/efiboot.img"
# A imagem FAT entra com o nome efiboot.img, no caminho que o El
# Torito vai apontar. Repare que ela vai INTEIRA, com bootloader e
# kernel dentro: é desta imagem que o firmware executa o BOOTX64.EFI,
# e é dentro dela que o bootloader acha o KERNEL.ELF — o mesmo arranjo
# do disco testado no QEMU, só que vindo do CD virtual.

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
# O xorriso é quem escreve a ISO9660 (o sistema de arquivos de CD) com
# a entrada de boot El Torito. A ordem importa: as opções de boot
# precisam vir juntas descrevendo a MESMA entrada (alt-boot + -e +
# no-emul-boot); separar ou esquecer uma gera uma ISO que monta como
# CD comum, mas não dá boot — o firmware simplesmente não acha a
# entrada EFI. O -o diz o arquivo de saída e o último argumento é a
# pasta de staging cujo conteúdo vira a raiz do CD.
# Por que -no-emul-boot: no boot de CD antigo, o firmware fingia que a
# imagem de boot era um disquete. Para UEFI isso não existe: o
# firmware monta a imagem FAT e executa o .EFI direto. Declarar
# emulação aqui faria o firmware tratar a nossa imagem FAT como
# disquete e o boot falhar.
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
# O SHA256 é a impressão digital da ISO: quem baixa roda sha256sum e
# compara; se um byte mudar no caminho, a impressão muda inteira.
# Rodamos de dentro de build/ (subshell com cd) para o arquivo .sha256
# guardar só o nome da ISO, sem caminho — assim a conferência funciona
# na pasta de quem baixou. O tee mostra a linha na tela E grava no
# arquivo ao mesmo tempo; sem ele, ou a gente via, ou gravava.
(cd "$RAIZ/build" && sha256sum "4uos-$VERSAO.iso" | tee "4uos-$VERSAO.iso.sha256")

echo "==> Pronto:"
ls -lh "$ISO"
echo "ISO: $ISO"
echo "Para testar: crie uma VM UEFI e anexe a ISO como CD/DVD (docs/como-testar.md)."
