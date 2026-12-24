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
#
# Quem chama este script: a pessoa desenvolvendo (para testar no QEMU
# com scripts/run-qemu.sh) e scripts/gerar-iso.sh (para a ISO da
# release). O que ele entrega: build/4uos.img, um arquivo que finge ser
# um disco FAT com EFI/BOOT/BOOTX64.EFI (o bootloader) e
# EFI/BOOT/KERNEL.ELF (o kernel) dentro. Os nomes não são gosto nosso:
# BOOTX64.EFI é o nome que o firmware UEFI procura sozinho num disco
# removível (o chamado caminho de reserva/fallback), e KERNEL.ELF é o
# nome que o bootloader abre na partição — mudar um lado sem o outro
# quebra o boot.
#
# Passo a passo do conjunto:
# 1. Compilar o bootloader para o alvo UEFI e o kernel para o alvo sem
#    sistema operacional (dois programas, dois alvos, um disco só).
# 2. Criar o arquivo-imagem vazio e formatá-lo como FAT16.
# 3. Criar as pastas EFI/BOOT dentro da imagem e conferir o tamanho.
# 4. Copiar os dois binários para dentro, com os nomes combinados.
# 5. Listar o conteúdo, para a pessoa ver o que foi gerado.
# `set -euo pipefail` é o cinto de segurança dos scripts do projeto:
# -e: para no primeiro comando que falhar (sem isso, o script seguiria
#     e geraria uma imagem pela metade com cara de sucesso);
# -u: usar variável não definida vira erro (pega erro de digitação em
#     nome de variável, que senão viraria texto vazio silencioso);
# -o pipefail: se um comando no meio de um encanamento (|) falhar, o
#     encanamento inteiro conta como falha, não só o último comando.
set -euo pipefail

# RAIZ é a pasta do projeto, descoberta a partir de onde ESTE script
# mora ($0 é o caminho dele; dirname pega a pasta, /.. sobe um nível).
# Assim o script funciona chamado de qualquer pasta, não só da raiz —
# caminho relativo solto quebraria conforme o lugar de onde chamam.
# As variáveis abaixo são os endereços combinados de cada artefato:
# onde o Cargo deixa cada binário compilado e onde a imagem vai nascer.
RAIZ="$(cd "$(dirname "$0")/.." && pwd)"
ALVO="x86_64-unknown-uefi"
EFI="$RAIZ/bootloader/target/$ALVO/release/bootloader.efi"
KERNEL="$RAIZ/kernel/target/x86_64-unknown-none/release/kernel"
IMAGEM="$RAIZ/build/4uos.img"

# Garante o Rust do rustup no PATH, mesmo em shell novo.
export PATH="$HOME/.cargo/bin:$PATH"

# Sem o cargo no PATH, a compilação falharia com "command not found"
# em shells que não carregaram o perfil do usuário (ex.: automação).

echo "==> Compilando o bootloader (Rust no_std, alvo $ALVO)"
(cd "$RAIZ/bootloader" && cargo build --release --target "$ALVO")

# O alvo x86_64-unknown-uefi gera um executável no formato que o
# firmware entende (PE/COFF, o mesmo formato dos .exe, com a extensão
# .efi). --release compila otimizado, como vai para a ISO; a versão de
# depuração seria maior e mais lenta sem necessidade no boot.
# Os parênteses criam uma subshell: o `cd` vale só dentro dela, e o
# script continua na pasta original ao sair — sem isso, os caminhos
# seguintes teriam que ser recalculados a cada passo.

echo "==> Compilando o kernel (Rust no_std, alvo x86_64-unknown-none)"
# Chamado de dentro de kernel/: é lá que o cargo encontra o
# .cargo/config.toml com o script de ligação (linker.ld).
(cd "$RAIZ/kernel" && cargo build --release --target x86_64-unknown-none)

# O kernel compila para x86_64-unknown-none: x86_64 sem sistema
# operacional nenhum por baixo (ele É o sistema). Entrar na pasta
# kernel/ é obrigatório, não estética: é lá que o Cargo encontra o
# .cargo/config.toml que manda usar o nosso linker.ld. Compilar de
# fora geraria um kernel com endereços errados, que o bootloader
# copiaría para o lugar errado.

echo "==> Gerando a imagem FAT/EFI em build/4uos.img"

# mkdir -p cria a pasta build/ se não existir e não reclama se já
# existir. rm -f apaga a imagem anterior: o mkfs.fat abaixo formata o
# arquivo do zero, e começar de um arquivo limpo garante que nenhum
# resto da imagem velha (arquivo apagado, por exemplo) sobreviva
# escondido dentro da nova. O -f faz o rm não falhar se não houver
# imagem anterior (primeira compilação).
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
# dd cria o arquivo-imagem cheio de zeros: if= é a origem (/dev/zero,
# a fonte infinita de bytes zero), of= é o destino, bs=1M count=N diz
# "N blocos de 1 MiB". status=none cala o relatório do dd para a saída
# do script ficar limpa. Este arquivo de zeros é o "disco virgem" que
# o mkfs.fat formata no passo seguinte; sem o tamanho certo aqui, a
# formatação não teria onde morar.
dd if=/dev/zero of="$IMAGEM" bs=1M count="$TAMANHO_MIB" status=none
# -s 1 = cluster de 1 setor (512 bytes): sem isso o mkfs.fat recusa
# criar FAT16 num volume tão pequeno.
mkfs.fat -F 16 -s 1 -n 4UOS "$IMAGEM" >/dev/null
mmd -i "$IMAGEM" ::/EFI
mmd -i "$IMAGEM" ::/EFI/BOOT

# mkfs.fat formata o arquivo como sistema de arquivos FAT:
# -F 16 escolhe FAT16 (ver o comentário acima sobre o tamanho);
# -s 1 usa cluster de 1 setor, sem o que o mkfs recusa o volume pequeno;
# -n 4UOS é o nome (rótulo) do volume, o que aparece ao montar o disco.
# O >/dev/null joga fora a saída informativa do mkfs; erros continuam
# aparecendo, porque vão para outro canal (stderr).
#
# mmd/mcopy/mdir são as mtools: ferramentas que mexem num sistema FAT
# dentro de um arquivo, SEM montar nada no sistema (sem sudo, sem
# /mnt). O -i diz qual imagem, e o caminho começando com :: significa
# "dentro da imagem" — é assim que as mtools distinguem o arquivo de
# dentro do arquivo de fora. Criamos EFI e depois EFI/BOOT, nesta
# ordem, porque a pasta filha só nasce se a mãe já existir.
# Conferência de segurança: se um dia bootloader + kernel crescerem
# além da imagem, falhamos aqui com mensagem clara em vez de gerar
# imagem quebrada.
# stat -c%s devolve o tamanho de um arquivo em bytes; somamos os dois
# binários e comparamos com a imagem menos uma folga de 512 KiB (para
# as tabelas do FAT e as entradas de pasta). A conferência fica ANTES
# das cópias de propósito: falhar aqui, com mensagem clara, é melhor
# que o mcopy falhar no meio e deixar uma imagem incompleta com cara
# de pronta. Se um dia os binários crescerem, a correção é aumentar
# TAMANHO_MIB — a mensagem de erro diz exatamente isso.
TAMANHO_TOTAL=$(( $(stat -c%s "$EFI") + $(stat -c%s "$KERNEL") ))
if [ "$TAMANHO_TOTAL" -gt $((TAMANHO_MIB * 1024 * 1024 - 512 * 1024)) ]; then
    echo "Erro: bootloader + kernel ($TAMANHO_TOTAL bytes) não cabem com folga em ${TAMANHO_MIB} MiB."
    echo "Aumente TAMANHO_MIB em scripts/build-image.sh."
    exit 1
fi
mcopy -i "$IMAGEM" "$EFI" ::/EFI/BOOT/BOOTX64.EFI
mcopy -i "$IMAGEM" "$KERNEL" ::/EFI/BOOT/KERNEL.ELF

# As cópias propriamente ditas, já com os nomes combinados: o binário
# do bootloader (bootloader.efi) entra como BOOTX64.EFI, o nome que o
# firmware procura sozinho; o do kernel (kernel, um ELF sem extensão)
# entra como KERNEL.ELF, o nome que o bootloader abre. Renomear na
# cópia é o ponto onde os dois contratos se encontram.


# mdir -/ lista o conteúdo da imagem recursivamente: é a prova visual
# de que os dois arquivos entraram, com os tamanhos, antes de testar.
echo "==> Pronto:"
mdir -i "$IMAGEM" -/ ::/
echo "Imagem: $IMAGEM"
echo "Para testar: scripts/run-qemu.sh"
