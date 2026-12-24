# 02 — Como compilar o 4UOS do zero

*Anterior: [01 — Como usar](01-como-usar.md) · Próximo:
[03 — Como criar a ISO e testar](03-como-criar-a-iso-e-testar.md)*

Neste capítulo você sai de um Linux limpo e chega aos dois programas do
sistema compilados: o **bootloader** (`bootloader.efi`) e o **kernel**
(um arquivo ELF chamado só `kernel`). Cada comando é explicado: o que ele
faz, para que serve cada opção e por que ele vem naquela ordem. No
capítulo seguinte, esses dois arquivos viram imagem de disco e ISO
bootável.

> **Só quer testar, sem compilar?** Baixe a ISO pronta da release e siga
> o [como testar](../como-testar.md). Compilar é para quem quer estudar e
> mexer no código.

## O que significa “compilar”

O código-fonte do 4UOS é texto em Rust, feito para humanos lerem. O
processador não entende texto: ele executa números (instruções de
máquina). **Compilar** é traduzir o texto para esses números, já no
formato que o próximo passo espera:

- o bootloader vira um arquivo **`.efi`** — o formato de programa que o
  firmware UEFI sabe carregar e executar;
- o kernel vira um arquivo **ELF** — o formato de executável do mundo
  Unix, que o nosso bootloader sabe ler e copiar para a memória.

Quem faz a tradução é o compilador Rust (`rustc`), comandado pela
ferramenta de build do Rust, o **Cargo**. Você quase nunca chama o
`rustc` na mão: chama o Cargo, e ele organiza tudo.

## Pré-requisitos

- Um **Linux** de 64 bits (os comandos abaixo são para Debian/Ubuntu e
  derivados, que usam o gerenciador de pacotes `apt`; em outras
  distribuições, os nomes dos pacotes são parecidos).
- Acesso à internet para baixar as ferramentas e o código.
- Alguns gigabytes livres em disco (a toolchain do Rust e os artefatos de
  build ocupam espaço; o sistema em si é pequeno).
- Permissão de administrador (`sudo`) só para instalar pacotes do sistema.

Não é preciso ter Rust instalado antes: o primeiro passo instala tudo na
sua pasta de usuário, sem mexer no sistema.

## Passo 1 — Instalar as ferramentas do sistema

Primeiro, atualize a lista de pacotes conhecidos e instale as ferramentas:

```bash
sudo apt update
sudo apt install -y git curl ca-certificates qemu-system-x86 ovmf \
    mtools dosfstools xorriso python3 python3-pil fonts-noto-core
```

O que cada pedaço faz:

- `sudo` — executa o comando como administrador. Instalar pacotes do
  sistema exige essa permissão; o resto do capítulo roda como usuário
  comum. O terminal vai pedir a sua senha (ela não aparece enquanto você
  digita — é normal).
- `apt update` — baixa a lista atualizada de pacotes disponíveis. Sem
  isso, o `apt install` pode procurar versões que não existem mais nos
  servidores e falhar.
- `apt install -y` — instala os pacotes listados. O `-y` responde “sim”
  automaticamente às perguntas de confirmação.
- `git` — baixa o código-fonte do repositório e controla as versões dele.
- `curl` e `ca-certificates` — baixam arquivos da internet com segurança;
  o instalador do Rust (passo 2) é baixado com `curl`.
- `qemu-system-x86` — o **QEMU**, emulador de PC onde o 4UOS roda para
  teste. É ele que fornece o comando `qemu-system-x86_64`.
- `ovmf` — o **OVMF**, firmware UEFI aberto que o QEMU usa para o PC
  emulado dar boot em modo UEFI (arquivos em `/usr/share/OVMF/`).
- `mtools` — ferramentas para criar pastas e copiar arquivos dentro de
  uma imagem FAT sem precisar montá-la (`mmd`, `mcopy`, `mdir`). É assim
  que o bootloader e o kernel entram na imagem de disco.
- `dosfstools` — cria sistemas de arquivos FAT (`mkfs.fat`), o formato de
  partição que o UEFI lê para achar o bootloader.
- `xorriso` — monta a **ISO** bootável (a imagem de CD/DVD) a partir da
  imagem FAT, no padrão El Torito que o UEFI entende.
- `python3` e `python3-pil` — Python 3 e a biblioteca de imagens Pillow,
  usados pelo script que gera os assets visuais e pela captura de tela do
  QEMU.
- `fonts-noto-core` — as fontes Noto Sans, usadas para pré-renderizar os
  textos e as fontes suaves do sistema no script de assets.

Se algum pacote já estiver instalado, o `apt` apenas avisa e segue em
frente — rodar o comando de novo não quebra nada.

## Passo 2 — Instalar o Rust com o rustup

O **rustup** é o instalador e gerenciador oficial do Rust: ele instala o
compilador (`rustc`), o Cargo e os *alvos* de compilação (explicados já
já), e mantém tudo atualizado na sua pasta de usuário (`~/.cargo` e
`~/.rustup`), sem precisar de `sudo`.

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Desmontando o comando:

- `curl ... https://sh.rustup.rs` — baixa o script oficial de instalação
  do rustup.
- `--proto '=https'` — só aceita baixar por HTTPS (conexão cifrada);
  recusa qualquer redirecionamento para um protocolo inseguro.
- `--tlsv1.2` — exige no mínimo a versão 1.2 do TLS, a cifra da conexão.
- `-sS` — modo silencioso (`-s`), mas ainda mostrando erros se algo der
  errado (`-S`).
- `-f` — se o servidor responder erro, falha em vez de salvar a página de
  erro como se fosse o script.
- `| sh` — entrega o script baixado direto para o interpretador de
  comandos executar. É o método oficial de instalação do Rust; o script
  pergunta antes de mexer no seu perfil do terminal — aceite o padrão
  (Enter).

Depois, carregue o caminho do Rust no terminal atual (o instalador já
deixa isso configurado para os próximos terminais):

```bash
source "$HOME/.cargo/env"
rustc --version
cargo --version
```

- `source "$HOME/.cargo/env"` — executa, no terminal atual, o arquivinho
  que coloca `~/.cargo/bin` no `PATH` (a lista de pastas onde o terminal
  procura comandos). Sem isso, `cargo` daria “comando não encontrado”
  neste terminal — os scripts do projeto também fazem esse ajuste
  sozinhos, por segurança.
- `rustc --version` e `cargo --version` — conferem a instalação,
  mostrando as versões. Se responderem com um número de versão, o Rust
  está pronto.

## Passo 3 — Clonar o código-fonte

```bash
git clone https://github.com/p33v3s-dev/4uos.git
cd 4uos
```

- `git clone <endereço>` — baixa uma cópia completa do repositório
  (código, documentação e histórico) para uma pasta nova chamada `4uos`.
- `cd 4uos` — entra na pasta do projeto. **Todos os comandos daqui em
  diante são executados de dentro dela** (ou das subpastas indicadas).

## Passo 4 — A toolchain fixada: `rust-toolchain.toml`

Na raiz do projeto existe um arquivo pequeno e muito importante:

```toml
[toolchain]
channel = "1.100.1"
targets = ["x86_64-unknown-uefi", "x86_64-unknown-none"]
profile = "minimal"
```

Ele **fixa** a versão do compilador e os alvos que o projeto usa. Quando
você roda qualquer comando `cargo` dentro da pasta do projeto, o rustup
lê esse arquivo e, se aquela versão exata ainda não estiver instalada,
baixa e usa ela automaticamente — sem você precisar pedir. Isso se chama
**build reproduzível**: todo mundo compila com o mesmo compilador, e uma
atualização do Rust não quebra o projeto de surpresa. Mudar a versão aqui
é uma decisão registrada, não um acidente.

Os dois **alvos** (*targets*) merecem explicação, porque são o coração do
projeto. Um alvo diz ao compilador *para que máquina e ambiente* gerar o
código:

- **`x86_64-unknown-uefi`** — processador x86-64 rodando como programa
  UEFI, ou seja, dentro do firmware, antes de existir sistema
  operacional. É o alvo do **bootloader**: o resultado é um arquivo
  `.efi` que o firmware carrega.
- **`x86_64-unknown-none`** — processador x86-64 *sem ambiente nenhum*
  (`none` = nenhum sistema por baixo, o chamado *bare-metal*, “metal
  pelado”). É o alvo do **kernel**: o resultado é um ELF que só roda
  porque o bootloader o coloca na memória e salta para ele.

O `profile = "minimal"` pede só o essencial da toolchain (compilador e
Cargo), sem documentação e extras — instalação mais leve.

Para conferir que a toolchain do projeto está ativa, de dentro da pasta:

```bash
rustc --version
rustup target list --installed
```

O primeiro comando deve mostrar a versão fixada no arquivo; o segundo
lista os alvos instalados, que devem incluir os dois acima. Se algum
alvo faltar (por exemplo, se você instalou o Rust antes de clonar),
instale na mão:

```bash
rustup target add x86_64-unknown-uefi x86_64-unknown-none
```

`rustup target add` baixa a biblioteca mínima de cada alvo (o código de
apoio para aquele ambiente). Sem o alvo instalado, o Cargo para com um
erro do tipo “can't find crate for `core`” — veja
[problemas comuns](07-problemas-comuns.md).

## Passo 5 — Compilar o bootloader

```bash
cd bootloader
cargo build --release --target x86_64-unknown-uefi
cd ..
```

O que acontece:

- `cd bootloader` — entra na pasta do bootloader. Cada peça do 4UOS é um
  *pacote* Rust próprio, com seu `Cargo.toml` (a ficha do pacote: nome,
  versão, dependências). O bootloader depende só da crate `comum` (o
  contrato BootInfo, compartilhado com o kernel) — nenhuma biblioteca
  externa, de propósito: falar direto com o firmware ensina exatamente o
  que ele entrega.
- `cargo build` — compila o pacote. Na primeira vez, o rustup também
  instala a toolchain fixada (passo 4), o que pode demorar um pouco;
  depois, só recompila o que mudou.
- `--release` — compila a versão final, otimizada e menor. Sem essa
  opção, o Cargo gera a versão de depuração, maior e mais lenta — para
  um sistema que vai numa ISO, queremos a enxuta. O perfil de release do
  projeto também define `panic = "abort"` (se algo der muito errado, o
  programa para em vez de tentar se recuperar) e otimização para tamanho
  (`opt-level = "s"`).
- `--target x86_64-unknown-uefi` — gera código para o ambiente UEFI, não
  para o seu Linux. Sem essa opção, o Cargo compilaria um programa
  comum do Linux — e o código `no_std` nem compilaria direito, porque ele
  pressupõe o firmware.

O resultado fica em:

```text
bootloader/target/x86_64-unknown-uefi/release/bootloader.efi
```

É um executável **PE32+ (EFI application)** — o formato que a
especificação UEFI manda o firmware carregar. Na v0.3.0 ele tem cerca de
4,2 MiB, porque carrega embutidos os assets da abertura: os 60 frames da
animação da logo e as máscaras dos textos, colados dentro do binário na
compilação (é o `include_bytes!` que você vê no código). Assim, o
bootloader não precisa decodificar GIF, PNG nem fonte — só copiar pixels.

## Passo 6 — Compilar o kernel

```bash
cd kernel
cargo build --release --target x86_64-unknown-none
cd ..
```

Parece igual ao passo anterior, mas há dois detalhes decisivos:

- **`--target x86_64-unknown-none`** — o kernel não roda dentro do
  firmware nem dentro de sistema nenhum: ele *é* o sistema. O alvo
  `none` gera código pelado para o processador, sem biblioteca padrão
  (`no_std`): nada de abrir arquivos, alocar memória ou imprimir texto
  “de graça” — tudo o que o kernel usa, ele mesmo implementa ou recebe do
  BootInfo.
- **Compilar de dentro da pasta `kernel/`** — lá dentro existe
  `kernel/.cargo/config.toml`, que manda o Cargo ligar o kernel com o
  nosso script de ligação (`kernel/linker.ld`). Esse script diz em que
  endereços físicos cada pedaço do kernel mora (a partir de 64 MiB:
  código, dados de leitura, dados mutáveis, área zerada), cada um
  começando numa página nova de 4 KiB. Compilar de fora da pasta faz o
  Cargo não achar essa configuração — por isso o script
  `build-image.sh` também entra na pasta antes de compilar.

O resultado fica em:

```text
kernel/target/x86_64-unknown-none/release/kernel
```

Sem extensão mesmo: é um executável **ELF 64-bit** estático (sem
bibliotecas dinâmicas para carregar depois). Na v0.3.0, cerca de 5,2 MiB
— também carrega os assets embutidos (a mesma animação do bootloader,
fontes proporcionais, avatar e cursor), para continuar a abertura sem
piscar e desenhar o ambiente gráfico. O bootloader lê esse ELF, copia
cada segmento carregável para o endereço físico que ele pede, zera o
resto e salta para o ponto de entrada (`_start`).

## O que é `no_std`, ELF e EFI — em português claro

- **`no_std`** — “sem biblioteca padrão”. Programas comuns usam a `std`
  do Rust para arquivos, rede, memória dinâmica e texto. Bootloader e
  kernel não têm sistema operacional por baixo para oferecer isso, então
  usam só o `core` (o núcleo mínimo da linguagem: números, textos fixos,
  fatias de memória) e implementam o resto na mão. É mais trabalho — e é
  exatamente a lição do projeto.
- **ELF** (*Executable and Linkable Format*) — o formato de executável do
  mundo Unix (Linux, FreeBSD). Um cabeçalho no início do arquivo diz onde
  fica a tabela de segmentos, e cada segmento diz: “copie estes bytes do
  arquivo para este endereço da memória”. O nosso bootloader faz
  exatamente isso com o kernel — um carregador de ELF pequeno e didático,
  em vez de esconder essa parte num bootloader pronto.
- **EFI** — aqui, o formato de programa do UEFI: um executável PE32+
  (parente do `.exe` do Windows, porque a especificação UEFI adotou esse
  formato) com a extensão `.efi`. O firmware procura um arquivo chamado
  `EFI/BOOT/BOOTX64.EFI` numa partição FAT e o executa — é o nosso
  bootloader. “BOOTX64” é o nome padrão para processadores x86-64: é
  assim que pendrives e ISOs bootáveis funcionam no mundo todo.

## Conferindo o resultado

```bash
ls -lh bootloader/target/x86_64-unknown-uefi/release/bootloader.efi \
       kernel/target/x86_64-unknown-none/release/kernel
file bootloader/target/x86_64-unknown-uefi/release/bootloader.efi \
     kernel/target/x86_64-unknown-none/release/kernel
```

- `ls -lh` — lista os arquivos com tamanho legível (`-l` formato longo,
  `-h` tamanhos como “4,2M” em vez de bytes crus).
- `file` — examina o conteúdo e diz o que cada arquivo é. O esperado:
  `PE32+ executable (EFI application) x86-64` para o bootloader e
  `ELF 64-bit LSB executable, x86-64, statically linked` para o kernel.

Se os dois comandos mostrarem isso, a compilação deu certo. As pastas
`target/` são só artefato de build: estão no `.gitignore` e nunca são
versionadas — apagar e recompilar sempre regenera tudo.

## Atalho: o script que faz os dois

Compilar na mão, como acima, é o jeito de aprender. No dia a dia, o
script `scripts/build-image.sh` faz os dois builds e já gera a imagem de
disco bootável:

```bash
scripts/build-image.sh
```

Ele é o assunto do próximo capítulo, junto com a ISO e os testes no QEMU.

---

*Anterior: [01 — Como usar](01-como-usar.md) · Próximo:
[03 — Como criar a ISO e testar](03-como-criar-a-iso-e-testar.md) — os
scripts passo a passo, a ISO com SHA256 e o sistema rodando na máquina
virtual.*
