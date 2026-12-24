# 03 — Como criar a ISO e testar

*Anterior: [02 — Como compilar](02-como-compilar.md) · Próximo:
[04 — Arquitetura a fundo](04-arquitetura-a-fundo.md)*

Compilar gera dois arquivos soltos: `bootloader.efi` e `kernel`. Para a
máquina (virtual) ligar neles, é preciso embalá-los do jeito que o
firmware UEFI espera: primeiro numa **imagem de disco FAT**, depois numa
**ISO** bootável. Este capítulo explica os quatro scripts do projeto, um
por um — o que cada um faz, o que entra e o que sai — e depois mostra
como testar no QEMU, no VirtualBox e no VMware.

```mermaid
flowchart LR
    fonte["Código-fonte<br/>bootloader/ + kernel/ + comum/"]
    assets["scripts/gerar-assets.py<br/>(arte e fontes viram pixels crus)"]
    img["scripts/build-image.sh<br/>→ build/4uos.img<br/>(disco FAT com EFI/BOOT/)"]
    iso["scripts/gerar-iso.sh<br/>→ build/4uos-v0.3.0.iso<br/>+ .sha256"]
    qemu["scripts/run-qemu.sh<br/>(QEMU + OVMF, captura a tela)"]
    vm["VirtualBox / VMware / QEMU<br/>(você usando o sistema)"]

    assets -.->|"assets embutidos<br/>na compilação"| fonte
    fonte --> img
    img --> iso
    img --> qemu
    iso --> vm
```

## Os quatro scripts, um por um

Todos ficam em `scripts/`, são comentados em português e podem ser lidos
como documentação: o que está aqui é o resumo fiel deles.

### `scripts/gerar-assets.py` — a arte vira pixels crus

**Para que serve:** o bootloader e o kernel rodam em Rust `no_std`, sem
sistema por baixo: decodificar PNG, GIF e fonte TTF lá dentro seria
código pesado e cheio de trechos `unsafe`. Então o trabalho pesado é
feito antes, no computador de desenvolvimento: este script em Python
converte a arte real e os textos para **pixels crus simples**, e o
sistema só copia esses pixels para a tela com mistura suave.

**Entradas:** a logo oficial do P33V3S (PNG) e a animação oficial do raio
(GIF de 60 frames), mais as fontes Noto Sans do sistema. Os caminhos
padrão apontam para os arquivos oficiais do projeto; outros caminhos
podem ser passados como argumentos:

```bash
scripts/gerar-assets.py [caminho-da-logo.png] [caminho-da-animacao.gif]
```

**Saídas** (já versionadas no repositório — você **não** precisa rodar
este script para compilar; ele só roda quando a arte muda):

- Em `bootloader/assets/`: `animacao.bin` (os 60 frames em formato
  compacto próprio: paleta de 256 cores + diferença entre frames +
  compressão simples, explicado no capítulo
  [04](04-arquitetura-a-fundo.md)), as máscaras de transparência dos
  textos da abertura e do modo detalhado (`titulo.alpha`,
  `subtitulo.alpha`, `dica.alpha`, `detalhe-*.alpha`), a logo estática
  (`logo.rgb`) e `assets.rs` com as dimensões e durações de cada asset,
  incluído pelo Rust na compilação.
- Em `kernel/assets/`: as fontes proporcionais suaves em sete tamanhos e
  pesos (`fonte-*.alpha` + `fontes.rs`), o avatar circular do login a
  partir da arte real (`avatar.rgb`) e as máscaras do cursor do mouse.

**Cuidados que o script toma:** recorta a arte pelo conteúdo com margem e
enquadra num quadrado preto, para a cauda orbital **nunca** ser cortada;
usa a mesma caixa de recorte para todos os frames, para nenhum frame
“pular” em relação ao outro; renderiza textos com supersampling (desenha
o dobro do tamanho e reduz) para a borda ficar suave, sem serrilhado; e
confere a ida e volta de cada frame da animação antes de gravar — se a
decodificação não devolver o frame exato, ele para com erro em vez de
gerar asset quebrado. Requer Python 3 + Pillow (`python3-pil`) e as
fontes Noto (`fonts-noto-core`), instalados no capítulo anterior.

### `scripts/build-image.sh` — compila e gera a imagem de disco

**Para que serve:** é o script do dia a dia. Compila bootloader e kernel
e gera `build/4uos.img`: um arquivo que é a imagem de um disco FAT
contendo exatamente o que o firmware procura:

```text
build/4uos.img  (disco FAT16 de 12 MiB)
└── EFI/
    └── BOOT/
        ├── BOOTX64.EFI   ← o bootloader (nome padrão do UEFI p/ x86-64)
        └── KERNEL.ELF    ← o kernel, que o bootloader carrega de lá
```

**Uso:** sem argumentos, da raiz do projeto:

```bash
scripts/build-image.sh
```

**Passo a passo do que ele faz:**

1. Coloca `~/.cargo/bin` no `PATH`, para o Cargo ser encontrado mesmo num
   terminal novo.
2. Compila o bootloader:
   `cargo build --release --target x86_64-unknown-uefi`, de dentro de
   `bootloader/` (o capítulo [02](02-como-compilar.md) explica cada
   opção).
3. Compila o kernel:
   `cargo build --release --target x86_64-unknown-none`, de dentro de
   `kernel/` — é lá que o Cargo encontra a configuração com o script de
   ligação.
4. Cria a imagem FAT vazia de 12 MiB:
   - `dd if=/dev/zero of=build/4uos.img bs=1M count=12` — cria um arquivo
     de 12 MiB só de zeros. `if` é a entrada (a fonte infinita de zeros
     `/dev/zero`), `of` é a saída (o arquivo), `bs=1M` é o tamanho de
     cada bloco (1 MiB) e `count=12` é quantos blocos.
   - `mkfs.fat -F 16 -s 1 -n 4UOS build/4uos.img` — formata o arquivo como
     FAT16. `-F 16` escolhe o FAT16 (o FAT32 exige volume bem maior para
     ser válido; neste tamanho, FAT16 é o formato certo e o UEFI lê
     normal), `-s 1` usa cluster de 1 setor (512 bytes) — sem isso o
     `mkfs.fat` recusa criar FAT16 num volume tão pequeno — e `-n 4UOS`
     dá o nome do volume.
5. Cria as pastas e copia os arquivos **sem montar nada**, com as
   mtools: `mmd -i build/4uos.img ::/EFI` cria a pasta (o `-i` diz em qual
   imagem trabalhar e `::/` é a raiz dela), e
   `mcopy -i build/4uos.img <arquivo> ::/EFI/BOOT/BOOTX64.EFI` copia o
   bootloader já com o nome padrão; idem o kernel como `KERNEL.ELF`.
   Antes de copiar, o script confere se bootloader + kernel cabem com
   folga nos 12 MiB e falha com mensagem clara se um dia crescerem além
   disso — melhor erro explicado do que imagem quebrada.
6. Mostra o conteúdo final com `mdir -i build/4uos.img -/ ::/` (lista a
   imagem recursivamente) e indica o próximo passo.

**Saída:** `build/4uos.img`. A pasta `build/` é artefato gerado, fora do
versionamento — apagar e rodar de novo regenera tudo.

### `scripts/gerar-iso.sh` — a ISO da release, com SHA256

**Para que serve:** gera a ISO bootável que vai anexada a cada release do
projeto, para baixar e testar em casa numa máquina virtual. Regra do
projeto: **toda release tem ISO**, sem compactar e fora do repositório
(para economizar espaço) — é baixar e usar direto.

**Uso:** passe a versão como argumento:

```bash
scripts/gerar-iso.sh v0.3.0
```

> Atenção: sem argumento, o script usa o padrão antigo `v0.1.1` no nome
> do arquivo. Passe sempre a versão que você quer gerar.

**O que é uma ISO bootável UEFI, em português claro:** a ISO é a imagem
de um CD/DVD — um único arquivo que a máquina virtual enxerga como disco
óptico inserido no drive. Para um CD dar boot em UEFI, ele usa o padrão
**El Torito**: dentro da ISO vai uma “imagem de boot EFI”, que é uma
pequena imagem FAT contendo `EFI/BOOT/BOOTX64.EFI` — exatamente a nossa
`build/4uos.img`. O firmware da VM lê o El Torito, monta essa imagem FAT,
acha o bootloader e executa. É o mesmo caminho de um pendrive bootável,
só que vindo do CD virtual.

**Passo a passo:**

1. Confere se o `xorriso` existe; se faltar, avisa como instalar em vez
   de falhar com mensagem críptica.
2. Roda `scripts/build-image.sh` (compila tudo e gera a imagem FAT).
3. Monta uma pasta temporária de *staging* só com
   `EFI/BOOT/efiboot.img` (a imagem FAT renomeada). Não vai uma segunda
   cópia visível do bootloader: ela dobraria o tamanho da ISO sem servir
   para o boot — ISO enxuta é regra do projeto.
4. Empacota com o `xorriso`. As opções, uma a uma:
   - `-as mkisofs` — usa a sintaxe clássica do `mkisofs`, a ferramenta
     tradicional de montar ISOs;
   - `-iso-level 3` — permite arquivos grandes dentro da ISO;
   - `-full-iso9660-filenames` — nomes longos, sem truncar para o formato
     antigo 8.3;
   - `-volid "4UOS"` — o nome do volume que aparece na VM;
   - `-eltorito-alt-boot` — declara uma entrada de boot alternativa, a do
     UEFI;
   - `-e EFI/BOOT/efiboot.img` — a imagem FAT de boot que o firmware vai
     montar;
   - `-no-emul-boot` — sem emulação de disquete: o firmware executa a
     imagem EFI diretamente, como manda o padrão UEFI;
   - `-o build/4uos-v0.3.0.iso` — o arquivo de saída (`-o` de *output*),
     seguido da pasta de staging que entra na ISO.
5. Calcula o **SHA256** da ISO e grava ao lado, em
   `build/4uos-v0.3.0.iso.sha256`, mostrando o código na tela.

**Saídas:** `build/4uos-<versão>.iso` (cerca de 13 MiB na v0.3.0) e o
arquivo `.sha256` correspondente.

### `scripts/run-qemu.sh` — prova rápida no QEMU, com captura de tela

**Para que serve:** roda a imagem `build/4uos.img` no QEMU com firmware
OVMF, **sem janela**, espera alguns segundos, fotografa a tela emulada e
encerra. É a prova automática de que o sistema acordou — as capturas das
entregas nasceram assim.

**Uso:**

```bash
scripts/run-qemu.sh [segundos] [screenshot.png]
```

Sem argumentos, espera 8 segundos e salva a captura no caminho padrão
histórico (`docs/entregas/v0.1.0/tela-inicial.png`) — passe um caminho
seu para não sobrescrever a prova antiga, por exemplo
`scripts/run-qemu.sh 12 /tmp/minha-tela.png`. Se a imagem ainda não
existe, ele avisa para rodar antes o `build-image.sh`.

**Como ele monta o PC emulado** (o comando QEMU de dentro do script,
opção por opção):

```bash
qemu-system-x86_64 \
    -machine q35 \
    -m 256M \
    -drive if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd \
    -drive if=pflash,format=raw,file=<cópia temporária das variáveis> \
    -drive format=raw,file=build/4uos.img \
    -display none \
    -monitor unix:<socket temporário>,server,nowait \
    -serial none
```

- `qemu-system-x86_64` — o emulador de PC completo de 64 bits.
- `-machine q35` — o modelo de placa-mãe emulada (o chipset Q35, moderno
  e bem suportado).
- `-m 256M` — 256 MiB de RAM para a máquina virtual. O 4UOS é leve; para
  usar interativamente, 512 MiB dão folga.
- `-drive if=pflash,...,readonly=on,file=OVMF_CODE_4M.fd` — o firmware
  UEFI (OVMF) como memória flash da placa-mãe, só leitura. `pflash` é o
  tipo de dispositivo que imita o chip de firmware real. Se o arquivo
  `_4M` não existir na sua distribuição, o script tenta o nome sem o
  sufixo (`OVMF_CODE.fd`).
- O segundo `-drive if=pflash` — as **variáveis** do firmware (configuração
  gravável, como a ordem de boot), numa cópia temporária: a original do
  sistema é só leitura, e cada teste começa limpo.
- `-drive format=raw,file=build/4uos.img` — a nossa imagem FAT como disco
  rígido virtual, em formato cru (`raw` = os bytes do arquivo são os
  bytes do disco). O firmware acha `EFI/BOOT/BOOTX64.EFI` nela e executa.
- `-display none` — sem janela: o teste roda nos bastidores.
- `-monitor unix:...,server,nowait` — o monitor de controle do QEMU num
  socket Unix temporário. É por ele que o script manda o comando
  `screendump` (fotografar a tela) e depois `quit` (encerrar), usando um
  trechinho de Python.
- `-serial none` — sem porta serial neste teste (o log de diagnóstico do
  kernel vai para a serial; para vê-lo, veja a variação interativa
  abaixo).

A captura do QEMU sai em formato PPM mesmo com nome `.png`; se o Pillow
estiver disponível, o script converte para PNG de verdade no final.

## Testar interativamente no QEMU

Para **usar** o sistema (teclado e mouse de verdade), rode a ISO como
CD-ROM, com janela. Da pasta onde a ISO está:

```bash
qemu-system-x86_64 -machine q35 -m 512M \
  -bios /usr/share/OVMF/OVMF_CODE_4M.fd \
  -cdrom 4uos-v0.3.0.iso -boot d
```

Opção por opção:

- `-machine q35` — a placa-mãe emulada, como no script.
- `-m 512M` — 512 MiB de RAM, folga confortável para esta fase.
- `-bios /usr/share/OVMF/OVMF_CODE_4M.fd` — carrega o firmware UEFI OVMF
  como a “BIOS” da máquina. É o jeito simples de ter UEFI no QEMU (o
  script usa o jeito completo, com flash gravável; para testar, este
  basta). Sem isso, o QEMU usa o firmware legado e o 4UOS **não** dá
  boot — ele só inicia em UEFI.
- `-cdrom 4uos-v0.3.0.iso` — anexa a ISO como CD inserido no drive.
- `-boot d` — manda dar boot pelo CD (`d` é o código do QEMU para
  CD-ROM; `c` seria o disco rígido).

Abre a janela do QEMU com a abertura animada. Clique dentro da janela
para o teclado e o mouse irem para a máquina virtual; a senha do login é
`4uos`. Para sair, feche a janela (ou Ctrl+C no terminal).

**Variação para ver o diário de bordo:** acrescente `-serial stdio` ao
comando e o log de diagnóstico do kernel (“login pronto”, “área de
trabalho pronta”, cliques) aparece no seu terminal, sem poluir a tela do
sistema. É a ferramenta de prova descrita no capítulo
[04](04-arquitetura-a-fundo.md).

**Aceleração (KVM):** se o seu Linux tiver `/dev/kvm` acessível,
acrescentar `-enable-kvm -cpu host` faz o processador emulado rodar quase
na velocidade real, e a animação e os redesenhos ficam bem mais suaves.
Sem KVM, a emulação é por software: funciona, mas desenhar cada quadro
demora mais — é limitação do emulador, não do 4UOS.

## Testar no VirtualBox e no VMware

O passo a passo completo, com os cliques de cada programa, está em
[como testar](../como-testar.md). O essencial, que vale para os dois:

1. Crie a máquina virtual como **Other / Other 64-bit**, com 512 MiB de
   RAM. Disco rígido é opcional nesta fase — a ISO roda direto do CD
   virtual.
2. **Ative o firmware UEFI** antes de ligar: no VirtualBox,
   *Configurações → Sistema → Placa-mãe → Ativar EFI (só SOs especiais)*;
   no VMware, *Settings → Options → Advanced → Firmware type: UEFI*.
   Sem isso, tela preta ou “No bootable device” — o 4UOS não dá boot em
   BIOS legado.
3. **Secure Boot desligado:** o bootloader do 4UOS não é assinado com
   chave da Microsoft (é um projeto de aprendizagem), então o Secure
   Boot precisa ficar desligado na VM. No VirtualBox ele já vem
   desligado por padrão; no VMware, deixe a opção *Enable Secure Boot*
   desmarcada ao escolher o firmware UEFI.
4. Anexe a ISO como **CD/DVD** e, se a VM tiver disco, coloque o CD como
   primeiro na ordem de boot.
5. Ligue, clique dentro da janela para capturar teclado e mouse, e entre
   com a senha `4uos`. Teclado e mouse **PS/2** (o padrão dessas VMs) são
   os suportados; USB ainda não.

## O painel de teste

Além da máquina virtual em casa, o projeto tem um **painel de teste** que
roda a ISO real em QEMU + OVMF e mostra a tela ao vivo, com controles
para ligar, parar, reiniciar e enviar teclas e cliques — é nele que cada
versão é provada antes de ser publicada, e as capturas deste manual
vieram de execuções assim (teclas e mouse enviados pelo monitor do
QEMU). Não há diferença de comportamento: é a mesma ISO da release, no
mesmo emulador. Se você está só usando o sistema, a VM em casa é o
caminho; o painel é a bancada de quem desenvolve.

## Baixar a ISO pronta da release

Sem compilar nada:

1. Abra a página de releases: <https://github.com/p33v3s-dev/4uos/releases>
2. Na release desejada (a mais recente é marcada como *Latest*), baixe
   `4uos-<versão>.iso` e o `4uos-<versão>.iso.sha256` anexados a ela.
3. Confira o SHA256 (abaixo) e crie a VM UEFI como descrito acima.

## Conferir o SHA256

O **SHA256** é a “impressão digital” do arquivo: um código de 64 dígitos
hexadecimais calculado a partir de todos os bytes. Se um único byte mudar
no download, o código muda inteiro. Conferir garante que a ISO chegou
íntegra — e que é exatamente a ISO que foi publicada.

No Linux, na pasta do download:

```bash
sha256sum 4uos-v0.3.0.iso
cat 4uos-v0.3.0.iso.sha256
```

Os dois códigos devem ser idênticos. Ou, de uma vez, deixando a
ferramenta conferir:

```bash
sha256sum -c 4uos-v0.3.0.iso.sha256
```

`-c` é *check*: lê o código esperado do arquivo `.sha256`, recalcula o da
ISO e responde `4uos-v0.3.0.iso: OK` se bater. No Windows (PowerShell):
`Get-FileHash .\4uos-v0.3.0.iso -Algorithm SHA256` e compare com o
conteúdo do `.sha256`. Se der diferente, o download veio corrompido:
apague e baixe de novo — não tente usar ISO com SHA errado.

---

*Anterior: [02 — Como compilar](02-como-compilar.md) · Próximo:
[04 — Arquitetura a fundo](04-arquitetura-a-fundo.md) — o boot quadro a
quadro, o BootInfo campo a campo e como cada peça funciona por dentro.*
