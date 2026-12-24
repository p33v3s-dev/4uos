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
#
# Quem chama: quem desenvolve, para ver a abertura sem janela e guardar
# a captura como prova visual da entrega. O que entrega: o arquivo de
# screenshot (PNG de verdade, convertido no fim) e nada mais — a
# máquina virtual morre ao final do script.
#
# Passo a passo do conjunto:
# 1. Localizar o firmware OVMF e conferir que a imagem existe.
# 2. Preparar cópia gravável das variáveis do firmware e o canal de
#    controle (monitor) do QEMU.
# 3. Ligar a máquina virtual em segundo plano, sem janela.
# 4. Esperar o boot desenhar, fotografar a tela pelo monitor e desligar.
# 5. Converter a captura para PNG de verdade, se o Pillow estiver aí.
# Cinto de segurança: -e para no primeiro erro, -u pega variável não
# definida, pipefail faz falha em encanamento contar como falha.
set -euo pipefail

# RAIZ: pasta do projeto a partir de onde o script mora.
# ESPERA e SCREENSHOT são os argumentos opcionais, com padrão:
# ${1:-8} = "primeiro argumento, ou 8 se ninguém passar". A espera
# precisa cobrir firmware + abertura desenhada; curta demais fotografa
# a tela do firmware, longa demais só demora o teste.
RAIZ="$(cd "$(dirname "$0")/.." && pwd)"
ESPERA="${1:-8}"
SCREENSHOT="${2:-$RAIZ/docs/entregas/v0.1.0/tela-inicial.png}"
IMAGEM="$RAIZ/build/4uos.img"
# O OVMF é o firmware UEFI de código aberto que o QEMU usa como
# "placa-mãe". Ele vem em duas metades: CODE (o firmware em si, só
# leitura) e VARS (as variáveis que o firmware grava, como a ordem de
# boot). Os nomes mudam conforme a distribuição (com ou sem o _4M),
# por isso tentamos um caminho e, se não existir, o outro.
OVMF_CODE="/usr/share/OVMF/OVMF_CODE_4M.fd"
OVMF_VARS="/usr/share/OVMF/OVMF_VARS_4M.fd"
[ -f "$OVMF_CODE" ] || OVMF_CODE="/usr/share/OVMF/OVMF_CODE.fd"
[ -f "$OVMF_VARS" ] || OVMF_VARS="/usr/share/OVMF/OVMF_VARS.fd"

# Sem imagem não há o que bootar: avisar com a correção ("rode o
# build-image.sh") é melhor que deixar o QEMU falhar com erro críptico
# de disco. O [ -f ... ] testa "existe e é arquivo comum".
[ -f "$IMAGEM" ] || { echo "Imagem não encontrada. Rode antes: scripts/build-image.sh"; exit 1; }

# Por que copiar as VARS em vez de usar o arquivo do sistema direto?
# Porque o firmware GRAVA nas variáveis durante o boot (ordem de boot,
# entradas novas). Usar o original exigiria permissão de escrita num
# arquivo do sistema e sujaria o firmware para os próximos testes;
# com uma cópia temporária, cada execução começa do mesmo estado limpo
# e nada vaza de um teste para o outro. O mktemp cria os arquivos com
# nome único em /tmp; o MONITOR usa -u porque quem cria o soquete é o
# QEMU — aqui só reservamos o nome. O trap apaga os dois ao sair,
# mesmo se o script falhar no meio.
# Cópia gravável das variáveis do firmware (a original é só leitura).
VARS_TMP="$(mktemp /tmp/4uos-ovmf-vars.XXXXXX.fd)"
MONITOR="$(mktemp -u /tmp/4uos-monitor.XXXXXX.sock)"
cp "$OVMF_VARS" "$VARS_TMP"
trap 'rm -f "$VARS_TMP" "$MONITOR"' EXIT

# Ligando a máquina virtual, opção por opção:
# -machine q35        placa-mãe moderna emulada (chipset Q35), a que
#                     combina com firmware UEFI atual.
# -m 256M             256 MiB de RAM: folga de sobra para bootloader +
#                     kernel, sem pesar no computador de quem testa.
# -drive if=pflash... as duas metades do OVMF como memória flash da
#                     placa: CODE somente leitura (readonly=on), VARS
#                     gravável (a nossa cópia). É assim que firmware de
#                     verdade mora numa placa; trocar a ordem ou usar
#                     um disco comum no lugar faz a máquina não bootar.
# -drive format=raw   a nossa imagem FAT como disco. format=raw avisa
#                     que o arquivo é a imagem crua do disco, sem
#                     cabeçalho de formato de VM. Não há tabela de
#                     partição: o FAT ocupa o disco inteiro, e o
#                     firmware acha o sistema de arquivos mesmo assim.
# -display none       sem janela: o teste roda em qualquer terminal,
#                     inclusive sem interface gráfica. A tela continua
#                     existindo por dentro — é ela que fotografamos.
# -monitor unix:...   canal de controle do QEMU num soquete Unix:
#                     é por ele que pedimos a foto (screendump) e o
#                     desligamento (quit) logo abaixo. server,nowait =
#                     escute neste endereço sem travar esperando conexão.
# -serial none        descarta a saída serial. Atenção: o log de
#                     diagnóstico do bootloader (log_serial) vai para a
#                     serial, então NESTE script ele não aparece; para
#                     enxergar o log, troque para -serial stdio numa
#                     execução manual.
# O & no fim roda o QEMU em segundo plano e o script segue; $! guarda
# o número do processo (PID) para esperarmos ele terminar no fim.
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

# O sleep é a espera combinada (argumento do script). Depois, o Python
# embutido conversa com o monitor do QEMU pelo soquete: conecta, lê a
# saudação, manda "screendump <arquivo>" (fotografa a tela emulada),
# espera um segundo a foto ser gravada e manda "quit" para desligar a
# máquina com educação — matar o processo no meio poderia deixar a
# captura pela metade. O heredoc (<<'PY') entrega o programa Python
# pela entrada padrão; as aspas em 'PY' impedem o shell de mexer no
# texto (variáveis $ do Python chegam intactas). Os argumentos depois
# do - viram sys.argv no Python: o caminho do soquete e o da foto.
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
# wait espera o QEMU terminar de verdade antes de mexermos no arquivo
# da foto (converter um arquivo ainda sendo gravado corromperia a
# captura). O || true impede que um código de saída estranho do QEMU
# derrube o script aqui, já com a foto tirada: o set -e pararia tudo.
wait "$QEMU_PID" 2>/dev/null || true

# Detalhe traiçoeiro: o screendump grava no formato PPM, mesmo que o
# nome termine em .png. Abrir isso em alguns visualizadores funciona
# (eles farejam o conteúdo), mas publicar como .png seria mentira de
# formato. Se o Pillow estiver instalado, abrimos e regravamos como
# PNG de verdade, num arquivo temporário trocado pelo definitivo com
# os.replace (troca atômica: nunca existe um PNG pela metade com o
# nome final). Sem Pillow, fica o PPM com nome .png — limite conhecido
# e avisado aqui, não escondido.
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
