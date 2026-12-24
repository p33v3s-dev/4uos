# 09 — Mapa do projeto: cada pasta e cada arquivo

*Anterior: [08 — Limitações, escopo e requisitos](08-limitacoes-escopo-e-requisitos.md)*

Este capítulo é o inventário completo do 4UOS: **para que serve cada
pasta e o que é cada arquivo, sem exceção**. Se um arquivo existe no
repositório, ele está explicado aqui — com o tipo dele (código, asset
gerado, documento, prova, configuração, licença ou marcador), quem usa
ou gera, e se pode editar à mão ou se é gerado por script.

Na versão atual são **28 pastas** (contando a raiz) e
**147 arquivos** versionados. A cobertura é conferida por script
comparando `git ls-files` com este documento: nenhum arquivo pode
ficar de fora quando o projeto crescer — arquivo novo entra no mapa
na mesma entrega.

## Como ler as tabelas

- **Arquivo** — o caminho completo a partir da raiz do projeto.
- **Tipo** — `código` (escrito à mão, é o sistema ou os scripts),
  `asset gerado` (pixels/medidas produzidos por script a partir da arte
  real e das fontes), `documento` (texto para ler), `prova` (captura
  real do sistema rodando no QEMU), `configuração` (ficha/regra que uma
  ferramenta lê), `licença` e `marcador` (arquivo vazio que só guarda
  uma pasta reservada no Git).
- **Tamanho** — quanto o arquivo ocupa hoje; ajuda a sentir onde mora
  o peso do projeto (a animação e as capturas são os maiores).
- **Editar à mão?** — a regra de ouro: asset gerado não se edita,
  regenera-se; prova histórica não se edita, captura-se outra; código
  e documento são feitos para editar, com comentário e revisão.

## Árvore completa do projeto

```text
4uos/
├── assets/
│   ├── .gitkeep
│   └── README.md
├── bootloader/
│   ├── assets/
│   │   ├── README.md
│   │   ├── animacao.bin
│   │   ├── assets.rs
│   │   ├── detalhe-1.alpha
│   │   ├── detalhe-2.alpha
│   │   ├── detalhe-3.alpha
│   │   ├── detalhe-4.alpha
│   │   ├── detalhe-5.alpha
│   │   ├── detalhe-6.alpha
│   │   ├── detalhe-7.alpha
│   │   ├── detalhe-titulo.alpha
│   │   ├── dica.alpha
│   │   ├── logo.rgb
│   │   ├── subtitulo.alpha
│   │   └── titulo.alpha
│   ├── src/
│   │   ├── README.md
│   │   └── main.rs
│   ├── Cargo.lock
│   ├── Cargo.toml
│   └── README.md
├── comum/
│   ├── src/
│   │   ├── README.md
│   │   └── lib.rs
│   ├── Cargo.toml
│   └── README.md
├── docs/
│   ├── conceito/
│   │   ├── README.md
│   │   └── conceito-4uos-v5.png
│   ├── entregas/
│   │   ├── v0.1.0/
│   │   │   ├── acorda.md
│   │   │   ├── boot-animado.gif
│   │   │   ├── boot-iso-enxuta-2.png
│   │   │   ├── boot-iso-enxuta.png
│   │   │   ├── boot-iso.gif
│   │   │   ├── boot-iso.png
│   │   │   ├── boot.gif
│   │   │   ├── tela-inicial-v2.png
│   │   │   ├── tela-inicial.png
│   │   │   └── visual.md
│   │   ├── v0.1.2/
│   │   │   ├── abertura-esc.png
│   │   │   ├── esc-modo-detalhado.md
│   │   │   ├── modo-detalhado.png
│   │   │   └── volta-abertura.png
│   │   ├── v0.2.0/
│   │   │   ├── abertura-kernel.png
│   │   │   ├── detalhado-kernel.png
│   │   │   ├── kernel-assume.md
│   │   │   ├── transicao-1.png
│   │   │   ├── transicao-2.png
│   │   │   ├── transicao-3.png
│   │   │   ├── transicao-4.png
│   │   │   ├── transicao-5.png
│   │   │   ├── transicao-6.png
│   │   │   └── volta-abertura.png
│   │   ├── v0.3.0/
│   │   │   ├── abertura.png
│   │   │   ├── ambiente-grafico.md
│   │   │   ├── area-de-trabalho.png
│   │   │   ├── janela-movida.png
│   │   │   ├── login-senha.png
│   │   │   ├── login.png
│   │   │   ├── menu-lancador.png
│   │   │   ├── shell-logado.png
│   │   │   ├── shell-texto.png
│   │   │   └── volta-grafico.png
│   │   └── README.md
│   ├── etapas/
│   │   ├── README.md
│   │   ├── etapa-01-ideia-e-objetivo.md
│   │   ├── etapa-02-pesquisa.md
│   │   ├── etapa-03-requisitos.md
│   │   ├── etapa-04-projeto-conceitual.md
│   │   ├── etapa-05-projeto-logico.md
│   │   ├── etapa-06-projeto-fisico.md
│   │   └── etapa-07-planejamento.md
│   ├── manual/
│   │   ├── 00-visao-geral.md
│   │   ├── 01-como-usar.md
│   │   ├── 02-como-compilar.md
│   │   ├── 03-como-criar-a-iso-e-testar.md
│   │   ├── 04-arquitetura-a-fundo.md
│   │   ├── 05-guia-do-codigo-fonte.md
│   │   ├── 06-glossario.md
│   │   ├── 07-problemas-comuns.md
│   │   ├── 08-limitacoes-escopo-e-requisitos.md
│   │   ├── 09-mapa-do-projeto.md
│   │   └── README.md
│   ├── telas/
│   │   ├── 01-abertura-animada.png
│   │   ├── 02-modo-detalhado-esc.png
│   │   ├── 03-login.png
│   │   ├── 04-login-senha.png
│   │   ├── 05-area-de-trabalho.png
│   │   ├── 06-janela-do-relogio.png
│   │   ├── 07-menu-lancador.png
│   │   ├── 08-shell-texto.png
│   │   ├── 09-shell-logado.png
│   │   └── README.md
│   ├── README.md
│   └── como-testar.md
├── drivers/
│   ├── .gitkeep
│   └── README.md
├── kernel/
│   ├── .cargo/
│   │   └── config.toml
│   ├── assets/
│   │   ├── README.md
│   │   ├── avatar.rgb
│   │   ├── cursor-contorno.alpha
│   │   ├── cursor-preenchimento.alpha
│   │   ├── fonte-grande.alpha
│   │   ├── fonte-leve.alpha
│   │   ├── fonte-media.alpha
│   │   ├── fonte-negrito.alpha
│   │   ├── fonte-normal.alpha
│   │   ├── fonte-pequena.alpha
│   │   ├── fonte-titulo.alpha
│   │   ├── fonte.alpha
│   │   ├── fonte.rs
│   │   └── fontes.rs
│   ├── src/
│   │   ├── drivers/
│   │   │   ├── README.md
│   │   │   ├── mod.rs
│   │   │   ├── mouse.rs
│   │   │   ├── relogio.rs
│   │   │   ├── serial.rs
│   │   │   ├── teclado.rs
│   │   │   └── tela.rs
│   │   ├── shell/
│   │   │   ├── README.md
│   │   │   ├── console.rs
│   │   │   ├── desktop.rs
│   │   │   ├── login.rs
│   │   │   └── mod.rs
│   │   ├── README.md
│   │   ├── animacao.rs
│   │   ├── main.rs
│   │   └── tempo.rs
│   ├── Cargo.lock
│   ├── Cargo.toml
│   ├── README.md
│   └── linker.ld
├── scripts/
│   ├── README.md
│   ├── build-image.sh
│   ├── gerar-assets.py
│   ├── gerar-iso.sh
│   └── run-qemu.sh
├── shell/
│   ├── .gitkeep
│   └── README.md
├── tests/
│   ├── .gitkeep
│   └── README.md
├── userland/
│   ├── .gitkeep
│   └── README.md
├── .gitignore
├── CHANGELOG.md
├── LICENSE
├── README.md
└── rust-toolchain.toml
```

## O que NÃO está no repositório (de propósito)

- `build/` — imagem e ISOs geradas pelos scripts. A ISO de cada versão
  vai **sem compactar, só como asset da release** no GitHub, nunca dentro
  do repositório e nunca numa pasta de releases.
- `target/` de cada crate — o que o Cargo gera ao compilar.
- A arte oficial do P33V3S — mora no repositório principal; aqui só
  entram os derivados gerados que o sistema embute.
- Credenciais, dados pessoais e memória do criador — nunca.

## Pasta raiz do projeto (`4uos/`) — Raiz do projeto

A vitrine e as regras gerais: apresentação, licença, histórico e a versão fixada do Rust. Entra só o essencial; código mora nas pastas de cada peça e documentação em `docs/`. Não entra artefato de compilação nem ISO — ISO só como asset da release.

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `.gitignore` | configuração | 140 B | Lista o que o Git deve ignorar: artefatos de compilação (`build/`, `target/` de cada crate) e cache do Python. Impede que binários gerados entrem no repositório. | Sim, à mão, quando surge um novo tipo de artefato gerado |
| `CHANGELOG.md` | documento | 4,9 KiB | Histórico de mudanças por versão, no formato Keep a Changelog + SemVer: o que cada release adicionou/corrigiu e o que está em “Não lançado”. | Sim, à mão (documento vivo) |
| `LICENSE` | licença | 1,3 KiB | Licença BSD 2-Clause do projeto: permite usar, copiar, modificar e redistribuir mantendo o copyright e a licença, sem garantia. É o único arquivo público com o nome do criador, no copyright. | Só com decisão registrada do criador |
| `README.md` | documento | 8,8 KiB | A porta de entrada do projeto: o que é o 4UOS, todas as telas reais, login/senha de demonstração para testar, o que faz e o que não foi projetado para fazer, limitações, requisitos e apontamentos para manual, código e etapas. | Sim, à mão (documento vivo) |
| `rust-toolchain.toml` | configuração | 237 B | Fixa a versão do Rust (1.100.1) e os alvos de compilação (`x86_64-unknown-uefi` do bootloader e `x86_64-unknown-none` do kernel), para a compilação ser reproduzível em qualquer máquina. | Só com decisão registrada — atualizar a versão é decisão, não acidente |

Subpastas: `assets/`, `bootloader/`, `comum/`, `docs/`, `drivers/`, `kernel/`, `scripts/`, `shell/`, `tests/`, `userland/` — cada uma com sua seção neste mapa.

## Pasta `assets/` — Artes compartilhadas (reservada)

Reservada para artes compartilhadas do sistema. Hoje vazia: os assets visuais moram junto de quem os embute (`bootloader/assets/` e `kernel/assets/`), gerados por script. Não entra arte oficial do P33V3S — ela mora no repositório principal; aqui só derivados gerados.

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `assets/.gitkeep` | marcador | 0 B | Arquivo vazio que só existe para o Git guardar a pasta `assets/` vazia — o Git não versiona pasta sem arquivo. A pasta está reservada para artes compartilhadas do sistema, quando houver arte fora de bootloader/kernel. | Não se edita; some quando o primeiro arquivo de verdade entrar na pasta |
| `assets/README.md` | documento | 823 B | Explica a pasta `assets/` (artes compartilhadas (reservada)) e lista seus arquivos, apontando para o mapa completo do projeto. | Sim, à mão (documento vivo) |

## Pasta `bootloader/` — O bootloader UEFI

O primeiro código nosso que roda ao ligar: acende a abertura animada, carrega o kernel e entrega o controle. Entra a crate do bootloader e seus assets embutidos. Não entra lógica do sistema depois do boot — isso é do kernel.

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `bootloader/Cargo.lock` | configuração | 229 B | Trava de versões das dependências do bootloader, gerada pelo Cargo: registra exatamente quais versões foram resolvidas (só `comum`, local), para compilar igual em qualquer máquina. | Não — gerado pelo Cargo ao compilar |
| `bootloader/Cargo.toml` | configuração | 490 B | A “ficha” da crate do bootloader para o Cargo: nome, versão, edição do Rust, licença, perfil de release (`panic = abort`, otimização por tamanho) e a única dependência, a crate `comum`. Sem dependências externas de propósito: falar direto com o UEFI ensina o que o firmware entrega. | Sim, à mão |
| `bootloader/README.md` | documento | 1,3 KiB | Explica a pasta `bootloader/` (o bootloader uefi) e lista seus arquivos, apontando para o mapa completo do projeto. | Sim, à mão (documento vivo) |

Subpastas: `bootloader/assets/`, `bootloader/src/` — cada uma com sua seção neste mapa.

## Pasta `comum/` — O contrato bootloader↔kernel

A crate compartilhada com os tipos da entrega de controle (`BootInfo`). Entra só o contrato, sem dependências e sem `std`. Não entra comportamento: quem age é bootloader e kernel.

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `comum/Cargo.toml` | configuração | 361 B | Ficha da crate `comum`: sem dependências e sem `std`, para compilar nos dois alvos (UEFI do bootloader e bare-metal do kernel). | Sim, à mão |
| `comum/README.md` | documento | 861 B | Explica a pasta `comum/` (o contrato bootloader↔kernel) e lista seus arquivos, apontando para o mapa completo do projeto. | Sim, à mão (documento vivo) |

Subpastas: `comum/src/` — cada uma com sua seção neste mapa.

## Pasta `docs/` — Toda a documentação

Manual, etapas da metodologia, entregas com provas, galeria de telas, conceito aprovado e guia de teste. Entra documento e captura de prova. Não entra código nem artefato de compilação.

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `docs/README.md` | documento | 1,7 KiB | Explica a pasta `docs/` (toda a documentação) e lista seus arquivos, apontando para o mapa completo do projeto. | Sim, à mão (documento vivo) |
| `docs/como-testar.md` | documento | 4,1 KiB | Guia curto para testar em casa: baixar a ISO da release, conferir o SHA256, criar a máquina virtual UEFI (VirtualBox, VMware ou QEMU) com Secure Boot desligado e o que esperar ao ligar. | Sim, à mão (documento vivo) |

Subpastas: `docs/conceito/`, `docs/entregas/`, `docs/etapas/`, `docs/manual/`, `docs/telas/` — cada uma com sua seção neste mapa.

## Pasta `drivers/` — Drivers separados (reservada)

Reservada para drivers como crates próprias no futuro. Hoje vazia: os drivers moram em `kernel/src/drivers/`.

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `drivers/.gitkeep` | marcador | 0 B | Arquivo vazio que só existe para o Git guardar a pasta `drivers/` vazia — o Git não versiona pasta sem arquivo. A pasta está reservada para drivers como crates separadas, se um dia saírem de dentro do kernel (hoje moram em `kernel/src/drivers/`). | Não se edita; some quando o primeiro arquivo de verdade entrar na pasta |
| `drivers/README.md` | documento | 658 B | Explica a pasta `drivers/` (drivers separados (reservada)) e lista seus arquivos, apontando para o mapa completo do projeto. | Sim, à mão (documento vivo) |

## Pasta `kernel/` — O kernel

O coração do sistema: assume a máquina sem firmware, continua a animação, mostra login, área de trabalho e Shell. Entra a crate do kernel, seu script de ligação, assets e módulos. Não entra programa de usuário separado (futuro `userland/`).

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `kernel/Cargo.lock` | configuração | 225 B | Trava de versões das dependências do kernel, gerada pelo Cargo (só `comum`, local). | Não — gerado pelo Cargo ao compilar |
| `kernel/Cargo.toml` | configuração | 517 B | Ficha da crate do kernel: nome, versão (acompanha a release), perfil de release e a única dependência, a crate `comum`. | Sim, à mão |
| `kernel/README.md` | documento | 1,6 KiB | Explica a pasta `kernel/` (o kernel) e lista seus arquivos, apontando para o mapa completo do projeto. | Sim, à mão (documento vivo) |
| `kernel/linker.ld` | configuração | 4,7 KiB | Script de ligação do kernel: diz ao linker onde cada pedaço mora na memória física (a partir de 64 MiB, cada seção numa página nova) e que a primeira instrução é o `_start`. O bootloader lê os segmentos gerados daqui e copia cada um para o endereço combinado. | Sim, à mão |

Subpastas: `kernel/.cargo/`, `kernel/assets/`, `kernel/src/` — cada uma com sua seção neste mapa.

## Pasta `scripts/` — Scripts de construção e prova

Os comandos do projeto em forma de script comentado: gerar assets, compilar e montar a imagem, gerar a ISO e rodar no QEMU. Entra script executável didático. Não entra código do sistema nem artefato gerado (vai para `build/`, fora do Git).

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `scripts/README.md` | documento | 1,5 KiB | Explica a pasta `scripts/` (scripts de construção e prova) e lista seus arquivos, apontando para o mapa completo do projeto. | Sim, à mão (documento vivo) |
| `scripts/build-image.sh` | código | 8,1 KiB | Compila bootloader e kernel e monta a imagem FAT/EFI bootável (`build/4uos.img`) com `EFI/BOOT/BOOTX64.EFI` e `EFI/BOOT/KERNEL.ELF` dentro, usando mtools sem montar nada. É a base tanto do teste no QEMU quanto da ISO. | Sim, à mão |
| `scripts/gerar-assets.py` | código | 41,0 KiB | O gerador de todos os assets visuais: converte a arte real da logo, o GIF da animação e as fontes Noto Sans nos formatos crus que bootloader e kernel embutem (`.alpha`, `.rgb`, `.bin` e os `.rs` de dimensões). Roda só quando a arte ou um texto muda; os assets gerados ficam versionados e o build só os embute. Requer Python 3 + Pillow. | Sim, à mão |
| `scripts/gerar-iso.sh` | código | 7,2 KiB | Gera a ISO bootável UEFI da release (`build/4uos-<versão>.iso` + `.sha256`), empacotando a imagem EFI como CD El Torito com xorriso. Regra do projeto: toda release tem ISO sem compactar, só como asset da release. | Sim, à mão |
| `scripts/run-qemu.sh` | código | 7,9 KiB | Roda a imagem no QEMU com firmware UEFI OVMF, sem janela, espera alguns segundos, fotografa a tela pelo monitor do QEMU (screendump) e encerra. É a bancada de prova das capturas. | Sim, à mão |

## Pasta `shell/` — Interface separada (reservada)

Reservada para a interface como crate própria no futuro. Hoje vazia: o shell mora em `kernel/src/shell/`.

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `shell/.gitkeep` | marcador | 0 B | Arquivo vazio que só existe para o Git guardar a pasta `shell/` vazia — o Git não versiona pasta sem arquivo. A pasta está reservada para a interface como crate separada, se um dia sair de dentro do kernel (hoje mora em `kernel/src/shell/`). | Não se edita; some quando o primeiro arquivo de verdade entrar na pasta |
| `shell/README.md` | documento | 650 B | Explica a pasta `shell/` (interface separada (reservada)) e lista seus arquivos, apontando para o mapa completo do projeto. | Sim, à mão (documento vivo) |

## Pasta `tests/` — Testes automatizados (reservada)

Reservada para a suíte de testes do projeto. Hoje vazia: a prova de cada entrega é o boot real no QEMU com capturas, guardadas em `docs/entregas/`.

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `tests/.gitkeep` | marcador | 0 B | Arquivo vazio que só existe para o Git guardar a pasta `tests/` vazia — o Git não versiona pasta sem arquivo. A pasta está reservada para testes automatizados do projeto (unitários/integração), conforme a pirâmide de testes do projeto físico. | Não se edita; some quando o primeiro arquivo de verdade entrar na pasta |
| `tests/README.md` | documento | 697 B | Explica a pasta `tests/` (testes automatizados (reservada)) e lista seus arquivos, apontando para o mapa completo do projeto. | Sim, à mão (documento vivo) |

## Pasta `userland/` — Programas do usuário (reservada)

Reservada para programas que rodam sobre o kernel como processos separados — o relógio é o primeiro candidato. Hoje vazia: o relógio ainda roda dentro do kernel.

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `userland/.gitkeep` | marcador | 0 B | Arquivo vazio que só existe para o Git guardar a pasta `userland/` vazia — o Git não versiona pasta sem arquivo. A pasta está reservada para programas do usuário como processos separados (o relógio é o primeiro candidato, na v0.7.0). | Não se edita; some quando o primeiro arquivo de verdade entrar na pasta |
| `userland/README.md` | documento | 725 B | Explica a pasta `userland/` (programas do usuário (reservada)) e lista seus arquivos, apontando para o mapa completo do projeto. | Sim, à mão (documento vivo) |

## Pasta `bootloader/assets/` — Assets embutidos no bootloader

Pixels crus gerados por script a partir da arte real e das fontes, colados no binário com `include_bytes!`. Entra só asset gerado + a etiqueta de dimensões. Não se edita à mão: muda-se a arte/script e regenera.

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `bootloader/assets/README.md` | documento | 3,3 KiB | Explica a pasta `bootloader/assets/` (assets embutidos no bootloader) e lista seus arquivos, apontando para o mapa completo do projeto. | Sim, à mão (documento vivo) |
| `bootloader/assets/animacao.bin` | asset gerado | 4,0 MiB | A animação real da logo (60 frames, 480×480) em formato compacto próprio: paleta de 256 cores + diferença (delta XOR) entre frames + compressão RLE simples. Origem: o GIF oficial da animação do raio, convertido por script. Quem lê: o bootloader (e o kernel, por referência, para continuar sem piscar). | Não — gerado por `scripts/gerar-assets.py`; mude o script/arte e regenere |
| `bootloader/assets/assets.rs` | asset gerado | 2,6 KiB | A “etiqueta” dos assets do bootloader: largura/altura de cada texto, tamanho e durações dos 60 frames da animação. Os pixels moram nos arquivos vizinhos e são colados no binário com `include_bytes!`; aqui ficam as dimensões, sem as quais os bytes crus não têm forma. | Não — gerado por `scripts/gerar-assets.py`; mude o script/arte e regenere |
| `bootloader/assets/detalhe-1.alpha` | asset gerado | 18,0 KiB | Máscara alpha (541×34) da linha 1 do modo detalhado do bootloader (Esc na abertura): “[ OK ] Firmware UEFI carregou o bootloader”. Uma linha por arquivo, na ordem em que aparecem na tela. | Não — gerado por `scripts/gerar-assets.py`; mude o script/arte e regenere |
| `bootloader/assets/detalhe-2.alpha` | asset gerado | 18,6 KiB | Máscara alpha (545×35) da linha 2 do modo detalhado do bootloader (Esc na abertura): “[ OK ] Tela GOP aberta e framebuffer pronto”. Uma linha por arquivo, na ordem em que aparecem na tela. | Não — gerado por `scripts/gerar-assets.py`; mude o script/arte e regenere |
| `bootloader/assets/detalhe-3.alpha` | asset gerado | 20,7 KiB | Máscara alpha (605×35) da linha 3 do modo detalhado do bootloader (Esc na abertura): “[ OK ] Memória do boot preparada pelo firmware”. Uma linha por arquivo, na ordem em que aparecem na tela. | Não — gerado por `scripts/gerar-assets.py`; mude o script/arte e regenere |
| `bootloader/assets/detalhe-4.alpha` | asset gerado | 19,4 KiB | Máscara alpha (567×35) da linha 4 do modo detalhado do bootloader (Esc na abertura): “[ OK ] Animação da logo carregada: 60 frames”. Uma linha por arquivo, na ordem em que aparecem na tela. | Não — gerado por `scripts/gerar-assets.py`; mude o script/arte e regenere |
| `bootloader/assets/detalhe-5.alpha` | asset gerado | 20,1 KiB | Máscara alpha (606×34) da linha 5 do modo detalhado do bootloader (Esc na abertura): “[ OK ] Teclado lido pelo Simple Text Input do UEFI”. Uma linha por arquivo, na ordem em que aparecem na tela. | Não — gerado por `scripts/gerar-assets.py`; mude o script/arte e regenere |
| `bootloader/assets/detalhe-6.alpha` | asset gerado | 25,2 KiB | Máscara alpha (758×34) da linha 6 do modo detalhado do bootloader (Esc na abertura): “[ OK ] Kernel carregado da partição EFI e pronto para assumir”. Uma linha por arquivo, na ordem em que aparecem na tela. | Não — gerado por `scripts/gerar-assets.py`; mude o script/arte e regenere |
| `bootloader/assets/detalhe-7.alpha` | asset gerado | 15,2 KiB | Máscara alpha (446×35) da linha 7 do modo detalhado do bootloader (Esc na abertura): “Pressione Esc para voltar à abertura”. Uma linha por arquivo, na ordem em que aparecem na tela. | Não — gerado por `scripts/gerar-assets.py`; mude o script/arte e regenere |
| `bootloader/assets/detalhe-titulo.alpha` | asset gerado | 18,1 KiB | Máscara alpha (475×39) do título do modo detalhado do bootloader: “4UOS · modo detalhado”. | Não — gerado por `scripts/gerar-assets.py`; mude o script/arte e regenere |
| `bootloader/assets/dica.alpha` | asset gerado | 11,9 KiB | Máscara alpha (394×31) da dica do rodapé da abertura: “Pressione Esc para ver os detalhes”. | Não — gerado por `scripts/gerar-assets.py`; mude o script/arte e regenere |
| `bootloader/assets/logo.rgb` | asset gerado | 1,2 MiB | A logo estática em pixels crus RGB888 (640×640, 3 bytes por pixel, sem cabeçalho), derivada da arte oficial reenquadrada com a cauda orbital inteira. Referência estática; a abertura usa a animação. | Não — gerado por `scripts/gerar-assets.py`; mude o script/arte e regenere |
| `bootloader/assets/subtitulo.alpha` | asset gerado | 10,2 KiB | Máscara alpha (306×34) do subtítulo “Iniciando o sistema”, em Noto Sans Light, exibido sob o nome na abertura. | Não — gerado por `scripts/gerar-assets.py`; mude o script/arte e regenere |
| `bootloader/assets/titulo.alpha` | asset gerado | 18,4 KiB | Máscara de transparência (1 byte por pixel, 254×74) do texto “4UOS” da abertura, renderizada da fonte Noto Sans Bold com suavização. A cor é escolhida na hora de desenhar; a máscara diz só “quanta tinta” há em cada pixel. | Não — gerado por `scripts/gerar-assets.py`; mude o script/arte e regenere |

## Pasta `bootloader/src/` — Código-fonte do bootloader

Um arquivo só, comentado passo a passo. Entra código Rust `no_std` do alvo UEFI. Não entra asset (fica em `bootloader/assets/`) nem código do kernel.

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `bootloader/src/README.md` | documento | 896 B | Explica a pasta `bootloader/src/` (código-fonte do bootloader) e lista seus arquivos, apontando para o mapa completo do projeto. | Sim, à mão (documento vivo) |
| `bootloader/src/main.rs` | código | 91,9 KiB | Todo o bootloader num arquivo só, comentado passo a passo: abre a tela GOP do firmware, toca a animação real da logo, lê o Esc (modo detalhado), carrega `EFI/BOOT/KERNEL.ELF` da partição EFI interpretando o ELF, monta o `BootInfo`, sai dos boot services e salta para o kernel sem apagar a tela. É o primeiro código nosso que roda ao ligar. | Sim, à mão |

## Pasta `comum/src/` — Código-fonte do contrato

O `lib.rs` com os tipos `repr(C)` da entrega. Entra definição de tipos e documentação do contrato. Não entra lógica de boot nem de kernel.

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `comum/src/README.md` | documento | 758 B | Explica a pasta `comum/src/` (código-fonte do contrato) e lista seus arquivos, apontando para o mapa completo do projeto. | Sim, à mão (documento vivo) |
| `comum/src/lib.rs` | código | 10,8 KiB | O contrato entre bootloader e kernel: os tipos `BootInfo`, `EstadoAnimacao`, `RegiaoMemoria` e `HoraBoot`, todos `repr(C)` (layout fixo na memória, byte a byte igual nos dois programas). Se um lado mudar o contrato, o outro para de compilar em vez de quebrar em silêncio no boot. | Sim, à mão |

## Pasta `docs/conceito/` — Conceito visual aprovado

A imagem de como o sistema deve ficar, aprovada pelo criador, que serve de referência para o visual real. Não entra captura do sistema rodando — isso fica em `docs/telas/` e `docs/entregas/`.

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `docs/conceito/README.md` | documento | 766 B | Explica a pasta `docs/conceito/` (conceito visual aprovado) e lista seus arquivos, apontando para o mapa completo do projeto. | Sim, à mão (documento vivo) |
| `docs/conceito/conceito-4uos-v5.png` | prova | 222,7 KiB | A imagem conceitual aprovada das quatro telas (1920×1080): abertura, modo detalhado, login e área de trabalho. É a referência visual que o sistema real deve reproduzir — desenho de conceito, não captura do sistema rodando. | Não — captura histórica de prova; não se edita, gera-se outra captura |

## Pasta `docs/entregas/` — Relato e prova de cada versão

Uma subpasta por versão entregue, com o relato do que foi feito e as capturas reais de prova no QEMU. É o diário de bordo das releases. Não entra documento vivo de uso — isso é o manual.

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `docs/entregas/README.md` | documento | 1,2 KiB | Explica a pasta `docs/entregas/` (relato e prova de cada versão) e lista seus arquivos, apontando para o mapa completo do projeto. | Sim, à mão (documento vivo) |

Subpastas: `docs/entregas/v0.1.0/`, `docs/entregas/v0.1.2/`, `docs/entregas/v0.2.0/`, `docs/entregas/v0.3.0/` — cada uma com sua seção neste mapa.

## Pasta `docs/etapas/` — As etapas da metodologia

Os documentos das etapas 1 a 7 (ideia, pesquisa, requisitos, projetos conceitual/lógico/físico e planejamento), aprovados pelo criador. São a fonte das decisões; o manual explica o resultado para leigo.

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `docs/etapas/README.md` | documento | 2,0 KiB | Explica a pasta `docs/etapas/` (as etapas da metodologia) e lista seus arquivos, apontando para o mapa completo do projeto. | Sim, à mão (documento vivo) |
| `docs/etapas/etapa-01-ideia-e-objetivo.md` | documento | 4,8 KiB | Etapa 1 — ideia e objetivo: o que é o 4UOS, objetivo de aprendizagem, experiência final desejada e não-objetivos. | Sim, à mão (documento vivo) |
| `docs/etapas/etapa-02-pesquisa.md` | documento | 4,7 KiB | Etapa 2 — pesquisa com evidências: UEFI x BIOS, bootloader próprio, Rust em tudo, QEMU+OVMF, fontes e riscos. | Sim, à mão (documento vivo) |
| `docs/etapas/etapa-03-requisitos.md` | documento | 7,1 KiB | Etapa 3 — requisitos aprovados: funcionais (RF), não funcionais (RNF), regras de negócio (RN), casos de uso e decisões abertas/fechadas. | Sim, à mão (documento vivo) |
| `docs/etapas/etapa-04-projeto-conceitual.md` | documento | 6,0 KiB | Etapa 4 — projeto conceitual: domínio, atores, fronteiras, contexto C4, glossário, imagem conceitual e diagramas de caso de uso. | Sim, à mão (documento vivo) |
| `docs/etapas/etapa-05-projeto-logico.md` | documento | 6,0 KiB | Etapa 5 — projeto lógico: módulos e responsabilidades, interfaces (BootInfo, eventos, desenho, chamadas), dados, fluxos e ADRs. | Sim, à mão (documento vivo) |
| `docs/etapas/etapa-06-projeto-fisico.md` | documento | 3,9 KiB | Etapa 6 — projeto físico: tecnologias e versões, estrutura de pastas, imagem bootável, segurança e plano de testes. | Sim, à mão (documento vivo) |
| `docs/etapas/etapa-07-planejamento.md` | documento | 4,7 KiB | Etapa 7 — planejamento: as entregas pequenas por versão, com critério de aceite de cada uma e a regra da ISO em toda release. | Sim, à mão (documento vivo) |

## Pasta `docs/manual/` — O manual completo

A documentação para qualquer pessoa compreender o sistema a fundo: uso, compilação, ISO, arquitetura, código, glossário, problemas, limitações e este mapa. Documento vivo, atualizado a cada entrega.

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `docs/manual/00-visao-geral.md` | documento | 15,9 KiB | Capítulo 00 — visão geral: o que é um sistema operacional, peça por peça com analogias, e o que o 4UOS já faz e ainda não faz. | Sim, à mão (documento vivo) |
| `docs/manual/01-como-usar.md` | documento | 14,4 KiB | Capítulo 01 — como usar: ligar, abertura, Esc, login, área de trabalho, janela do relógio, Shell de texto e desligar, com telas. | Sim, à mão (documento vivo) |
| `docs/manual/02-como-compilar.md` | documento | 14,6 KiB | Capítulo 02 — como compilar do zero: instalar ferramentas e compilar bootloader e kernel, comando por comando explicado. | Sim, à mão (documento vivo) |
| `docs/manual/03-como-criar-a-iso-e-testar.md` | documento | 16,3 KiB | Capítulo 03 — como criar a ISO e testar: os scripts passo a passo, SHA256, QEMU/VirtualBox/VMware e o painel. | Sim, à mão (documento vivo) |
| `docs/manual/04-arquitetura-a-fundo.md` | documento | 35,2 KiB | Capítulo 04 — arquitetura a fundo: o boot quadro a quadro, BootInfo, memória, framebuffer, animação, PS/2, RTC/TSC, desenho e janelas. | Sim, à mão (documento vivo) |
| `docs/manual/05-guia-do-codigo-fonte.md` | documento | 23,0 KiB | Capítulo 05 — guia do código-fonte: onde cada peça mora, ordem de leitura para leigo e os conjuntos de comandos que só fazem sentido juntos. | Sim, à mão (documento vivo) |
| `docs/manual/06-glossario.md` | documento | 15,8 KiB | Capítulo 06 — glossário: todos os termos técnicos do projeto em português claro. | Sim, à mão (documento vivo) |
| `docs/manual/07-problemas-comuns.md` | documento | 12,9 KiB | Capítulo 07 — problemas comuns: tela preta, Secure Boot, SHA diferente, ferramenta faltando e outras dores conhecidas, com solução. | Sim, à mão (documento vivo) |
| `docs/manual/08-limitacoes-escopo-e-requisitos.md` | documento | 10,1 KiB | Capítulo 08 — limitações, escopo e requisitos: login/senha de teste, o que faz, o que não foi projetado para fazer, limitações e RF/RNF/inversos com estado. | Sim, à mão (documento vivo) |
| `docs/manual/09-mapa-do-projeto.md` | documento | 57,0 KiB | Este capítulo: o mapa completo do projeto — para que serve cada pasta e o que é cada arquivo, sem exceção, com tipo, origem e se pode editar à mão. | Sim, à mão (documento vivo) |
| `docs/manual/README.md` | documento | 6,9 KiB | Índice do manual completo: para quem é, ordem de leitura, mapa rápido do sistema e apontamentos para os demais documentos. | Sim, à mão (documento vivo) |

## Pasta `docs/telas/` — Galeria de telas reais

As capturas do sistema rodando, numeradas na ordem do uso e com legendas, para mostrar como o 4UOS é sem precisar ligar nada.

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `docs/telas/01-abertura-animada.png` | prova | 119,1 KiB | Captura real da abertura animada (logo com a luz no rabo orbital e a dica do Esc). Cópia da captura da entrega correspondente, para a galeria ficar estável. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/telas/02-modo-detalhado-esc.png` | prova | 86,5 KiB | Captura real do modo detalhado do kernel após apertar Esc. Cópia da captura da entrega correspondente, para a galeria ficar estável. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/telas/03-login.png` | prova | 86,6 KiB | Captura real da tela de login, com avatar, campo de senha e a senha de demonstração indicada. Cópia da captura da entrega correspondente, para a galeria ficar estável. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/telas/04-login-senha.png` | prova | 85,2 KiB | Captura real do login com a senha digitada, mostrada como bolinhas. Cópia da captura da entrega correspondente, para a galeria ficar estável. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/telas/05-area-de-trabalho.png` | prova | 88,2 KiB | Captura real da área de trabalho estilo KDE com a janela do relógio aberta. Cópia da captura da entrega correspondente, para a galeria ficar estável. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/telas/06-janela-do-relogio.png` | prova | 85,4 KiB | Captura real da janela do relógio arrastada para outra posição, provando o arrasto. Cópia da captura da entrega correspondente, para a galeria ficar estável. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/telas/07-menu-lancador.png` | prova | 104,8 KiB | Captura real do menu do lançador aberto a partir da barra de tarefas. Cópia da captura da entrega correspondente, para a galeria ficar estável. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/telas/08-shell-texto.png` | prova | 25,4 KiB | Captura real do Shell de texto (Ctrl+Alt+F2) pedindo usuário e senha. Cópia da captura da entrega correspondente, para a galeria ficar estável. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/telas/09-shell-logado.png` | prova | 39,0 KiB | Captura real do Shell de texto após o login. Cópia da captura da entrega correspondente, para a galeria ficar estável. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/telas/README.md` | documento | 3,4 KiB | Galeria das telas reais do sistema, na ordem em que aparecem ao ligar, com legenda didática de cada uma. As imagens são cópias das capturas das entregas, com nomes numerados. | Sim, à mão (documento vivo) |

## Pasta `kernel/.cargo/` — Configuração de compilação do kernel

Configuração que o Cargo lê ao compilar de dentro de `kernel/`: script de ligação próprio e endereços fixos. Entra só configuração de build. Não entra código.

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `kernel/.cargo/config.toml` | configuração | 2,0 KiB | Configuração de compilação só do kernel: manda o Cargo usar o `linker.ld` próprio e endereços fixos (sem relocação) no alvo `x86_64-unknown-none`. Por isso o script de build compila de dentro da pasta `kernel/` — de fora, o Cargo não encontraria este arquivo. | Sim, à mão |

## Pasta `kernel/assets/` — Assets embutidos no kernel

Fontes pré-renderizadas, avatar do login e cursor do mouse, gerados por script e embutidos no binário. Não se edita à mão: regenera-se com `scripts/gerar-assets.py`.

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `kernel/assets/README.md` | documento | 3,1 KiB | Explica a pasta `kernel/assets/` (assets embutidos no kernel) e lista seus arquivos, apontando para o mapa completo do projeto. | Sim, à mão (documento vivo) |
| `kernel/assets/avatar.rgb` | asset gerado | 300,0 KiB | A logo em pixels crus RGB888 (320×320) para o avatar circular da tela de login, derivada da arte oficial com a cauda inteira e respiro. | Não — gerado por `scripts/gerar-assets.py`; mude o script/arte e regenere |
| `kernel/assets/cursor-contorno.alpha` | asset gerado | 1,1 KiB | Máscara alpha (28×40) do contorno da seta do mouse: a borda que separa a seta do fundo. | Não — gerado por `scripts/gerar-assets.py`; mude o script/arte e regenere |
| `kernel/assets/cursor-preenchimento.alpha` | asset gerado | 1,1 KiB | Máscara alpha (28×40) do preenchimento da seta do mouse: onde a seta é “tinta”. | Não — gerado por `scripts/gerar-assets.py`; mude o script/arte e regenere |
| `kernel/assets/fonte-grande.alpha` | asset gerado | 387,9 KiB | Atlas da fonte proporcional “grande” (linha de 89 px): máscara alpha de cada um dos 126 caracteres, para números grandes do relógio digital. Origem: Noto Sans renderizada por script com suavização. | Não — gerado por `scripts/gerar-assets.py`; mude o script/arte e regenere |
| `kernel/assets/fonte-leve.alpha` | asset gerado | 37,3 KiB | Atlas da fonte proporcional “leve” (linha de 30 px): máscara alpha de cada um dos 126 caracteres, para texto comum em peso leve (Light). Origem: Noto Sans renderizada por script com suavização. | Não — gerado por `scripts/gerar-assets.py`; mude o script/arte e regenere |
| `kernel/assets/fonte-media.alpha` | asset gerado | 55,9 KiB | Atlas da fonte proporcional “media” (linha de 36 px): máscara alpha de cada um dos 126 caracteres, para textos de destaque médio. Origem: Noto Sans renderizada por script com suavização. | Não — gerado por `scripts/gerar-assets.py`; mude o script/arte e regenere |
| `kernel/assets/fonte-negrito.alpha` | asset gerado | 48,9 KiB | Atlas da fonte proporcional “negrito” (linha de 33 px): máscara alpha de cada um dos 126 caracteres, para textos em negrito, como títulos de janela. Origem: Noto Sans renderizada por script com suavização. | Não — gerado por `scripts/gerar-assets.py`; mude o script/arte e regenere |
| `kernel/assets/fonte-normal.alpha` | asset gerado | 38,5 KiB | Atlas da fonte proporcional “normal” (linha de 30 px): máscara alpha de cada um dos 126 caracteres, para texto comum da interface. Origem: Noto Sans renderizada por script com suavização. | Não — gerado por `scripts/gerar-assets.py`; mude o script/arte e regenere |
| `kernel/assets/fonte-pequena.alpha` | asset gerado | 25,3 KiB | Atlas da fonte proporcional “pequena” (linha de 25 px): máscara alpha de cada um dos 126 caracteres, para textos miúdos, como a data da barra de tarefas. Origem: Noto Sans renderizada por script com suavização. | Não — gerado por `scripts/gerar-assets.py`; mude o script/arte e regenere |
| `kernel/assets/fonte-titulo.alpha` | asset gerado | 150,6 KiB | Atlas da fonte proporcional “titulo” (linha de 56 px): máscara alpha de cada um dos 126 caracteres, para títulos grandes, como o nome do usuário no login. Origem: Noto Sans renderizada por script com suavização. | Não — gerado por `scripts/gerar-assets.py`; mude o script/arte e regenere |
| `kernel/assets/fonte.alpha` | asset gerado | 44,8 KiB | Atlas de glifos de célula fixa (14×26 por caractere, 126 caracteres): uma máscara alpha por caractere, na ordem de `CARACTERES`. Nasceu para o modo detalhado do kernel; hoje as fontes proporcionais fazem o trabalho gráfico. | Não — gerado por `scripts/gerar-assets.py`; mude o script/arte e regenere |
| `kernel/assets/fonte.rs` | asset gerado | 1,4 KiB | A ordem oficial dos 126 caracteres (`CARACTERES`) que todos os atlas de fonte seguem, e o tamanho da célula fixa legada. Mudar a ordem sem regenerar os atlas trocaria todas as letras de lugar. | Não — gerado por `scripts/gerar-assets.py`; mude o script/arte e regenere |
| `kernel/assets/fontes.rs` | asset gerado | 5,2 KiB | As medidas das fontes proporcionais do ambiente gráfico: altura da linha e largura de avanço de cada caractere, por tamanho/peso. É a “etiqueta” dos arquivos `fonte-<nome>.alpha`. | Não — gerado por `scripts/gerar-assets.py`; mude o script/arte e regenere |

## Pasta `kernel/src/` — Código-fonte do kernel

O maestro (`main.rs`), a animação continuada, o tempo (TSC) e as subpastas de drivers e interface. Entra código Rust `no_std` bare-metal. Não entra asset nem script.

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `kernel/src/README.md` | documento | 1,5 KiB | Explica a pasta `kernel/src/` (código-fonte do kernel) e lista seus arquivos, apontando para o mapa completo do projeto. | Sim, à mão (documento vivo) |
| `kernel/src/animacao.rs` | código | 12,0 KiB | Continua a animação real da logo no kernel sem piscar: decodifica os frames em silêncio até o ponto em que o bootloader entregou e desenha do frame seguinte. Usa os mesmos assets do bootloader, por referência — uma fonte só da arte. | Sim, à mão |
| `kernel/src/main.rs` | código | 34,6 KiB | O maestro do kernel: recebe o `BootInfo`, continua a abertura animada, alterna o modo detalhado com Esc, faz o fade para o login, roda o laço principal entregando teclado/mouse às telas e alterna o Shell com Ctrl+Alt+F2/F1. Também guarda o tratador de pânico. | Sim, à mão |
| `kernel/src/tempo.rs` | código | 7,6 KiB | Tempo sem firmware: lê o contador do processador (TSC) e descobre sua frequência via CPUID para esperar milissegundos e dar ritmo à animação e às telas. | Sim, à mão |

Subpastas: `kernel/src/drivers/`, `kernel/src/shell/` — cada uma com sua seção neste mapa.

## Pasta `docs/entregas/v0.1.0/` — Entrega v0.1.0/v0.1.1

“Acorda” e a abertura animada idêntica ao conceito, com as primeiras provas de boot e de ISO.

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `docs/entregas/v0.1.0/acorda.md` | documento | 4,4 KiB | Relato da entrega v0.1.0 “Acorda”: o bootloader UEFI em Rust acende a tela inicial no QEMU+OVMF, com explicação de UEFI/GOP/framebuffer e o critério de aceite cumprido. | Sim, à mão (documento vivo) |
| `docs/entregas/v0.1.0/boot-animado.gif` | prova | 1,1 MiB | GIF (25 quadros, 960×600) da abertura animada rodando no QEMU, com a luz avançando pelo rabo orbital. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/entregas/v0.1.0/boot-iso-enxuta-2.png` | prova | 118,1 KiB | Segunda captura da ISO enxuta, em outro quadro da animação — o par prova que a animação está viva, não congelada. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/entregas/v0.1.0/boot-iso-enxuta.png` | prova | 142,5 KiB | Primeira captura do boot da ISO enxuta (6,4 MiB), provando que a imagem menor continua bootando igual. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/entregas/v0.1.0/boot-iso.gif` | prova | 781,9 KiB | GIF (19 quadros, 960×600) do boot a partir da ISO, com a animação rodando. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/entregas/v0.1.0/boot-iso.png` | prova | 124,2 KiB | Captura provando o boot a partir da ISO como CD-ROM no QEMU+OVMF. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/entregas/v0.1.0/boot.gif` | prova | 17,1 KiB | GIF curto (3 quadros, 960×600) do primeiro boot da v0.1.0 no QEMU. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/entregas/v0.1.0/tela-inicial-v2.png` | prova | 115,7 KiB | Captura da abertura já com o visual idêntico ao conceito: arte real da logo e fonte suave (v0.1.1). | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/entregas/v0.1.0/tela-inicial.png` | prova | 5,7 KiB | Primeira captura de prova da v0.1.0: a tela inicial desenhada pelo bootloader no QEMU (1280×800). | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/entregas/v0.1.0/visual.md` | documento | 6,3 KiB | Relato do visual do bootloader idêntico ao conceito (v0.1.1): arte real embutida, fonte suave, animação real e as provas em captura/GIF. | Sim, à mão (documento vivo) |

## Pasta `docs/entregas/v0.1.2/` — Entrega v0.1.2

“Esc, modo detalhado”: a troca do Ctrl+Alt+Del pelo Esc, com capturas dos três estados.

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `docs/entregas/v0.1.2/abertura-esc.png` | prova | 137,6 KiB | Captura da abertura com a nova dica “Pressione Esc para ver os detalhes” (v0.1.2). | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/entregas/v0.1.2/esc-modo-detalhado.md` | documento | 2,5 KiB | Relato da entrega v0.1.2: Esc alterna o modo detalhado na abertura, e por que Ctrl+Alt+Del foi descartado (reinicia ou entra na BIOS). | Sim, à mão (documento vivo) |
| `docs/entregas/v0.1.2/modo-detalhado.png` | prova | 101,6 KiB | Captura do modo detalhado do bootloader após o Esc, com as mensagens reais do boot. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/entregas/v0.1.2/volta-abertura.png` | prova | 143,2 KiB | Captura da volta à abertura animada após o segundo Esc. | Não — captura histórica de prova; não se edita, gera-se outra captura |

## Pasta `docs/entregas/v0.2.0/` — Entrega v0.2.0

“Kernel assume”: a entrega de controle sem piscar, com a sequência de quadros da transição.

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `docs/entregas/v0.2.0/abertura-kernel.png` | prova | 122,9 KiB | Captura da abertura já continuada pelo kernel, sem piscar na transição (v0.2.0). | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/entregas/v0.2.0/detalhado-kernel.png` | prova | 86,5 KiB | Captura do modo detalhado do próprio kernel: “kernel assumiu”, memória, resolução, RTC e teclado. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/entregas/v0.2.0/kernel-assume.md` | documento | 3,8 KiB | Relato da entrega v0.2.0 “Kernel assume”: bootloader carrega o kernel, entrega o BootInfo, sai dos boot services e o kernel continua a animação sem piscar. | Sim, à mão (documento vivo) |
| `docs/entregas/v0.2.0/transicao-1.png` | prova | 14,6 KiB | Quadro 1 de 6 da sequência da transição bootloader→kernel: nenhum quadro preto, provando que a animação não pisca na entrega. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/entregas/v0.2.0/transicao-2.png` | prova | 123,6 KiB | Quadro 2 de 6 da sequência da transição bootloader→kernel: nenhum quadro preto, provando que a animação não pisca na entrega. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/entregas/v0.2.0/transicao-3.png` | prova | 140,7 KiB | Quadro 3 de 6 da sequência da transição bootloader→kernel: nenhum quadro preto, provando que a animação não pisca na entrega. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/entregas/v0.2.0/transicao-4.png` | prova | 119,8 KiB | Quadro 4 de 6 da sequência da transição bootloader→kernel: nenhum quadro preto, provando que a animação não pisca na entrega. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/entregas/v0.2.0/transicao-5.png` | prova | 121,2 KiB | Quadro 5 de 6 da sequência da transição bootloader→kernel: nenhum quadro preto, provando que a animação não pisca na entrega. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/entregas/v0.2.0/transicao-6.png` | prova | 124,9 KiB | Quadro 6 de 6 da sequência da transição bootloader→kernel: nenhum quadro preto, provando que a animação não pisca na entrega. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/entregas/v0.2.0/volta-abertura.png` | prova | 142,3 KiB | Captura da volta à abertura animada a partir do modo detalhado do kernel. | Não — captura histórica de prova; não se edita, gera-se outra captura |

## Pasta `docs/entregas/v0.3.0/` — Entrega v0.3.0

“Ambiente gráfico”: login, área de trabalho, relógio, mouse e Shell, com captura de cada tela.

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `docs/entregas/v0.3.0/abertura.png` | prova | 119,1 KiB | Captura da abertura animada na v0.3.0, antes do fade para o login. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/entregas/v0.3.0/ambiente-grafico.md` | documento | 4,1 KiB | Relato da entrega v0.3.0 “Ambiente gráfico”: login, área de trabalho KDE, janela do relógio, mouse PS/2 e Shell, com o que funciona e os limites honestos. | Sim, à mão (documento vivo) |
| `docs/entregas/v0.3.0/area-de-trabalho.png` | prova | 88,2 KiB | Captura da área de trabalho estilo KDE com barra de tarefas e janela do relógio aberta. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/entregas/v0.3.0/janela-movida.png` | prova | 85,4 KiB | Captura da janela do relógio após ser arrastada, provando mover/focar. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/entregas/v0.3.0/login-senha.png` | prova | 85,2 KiB | Captura do login com a senha de demonstração digitada, em bolinhas. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/entregas/v0.3.0/login.png` | prova | 86,6 KiB | Captura da tela de login idêntica ao Windows no layout, com arte própria (v0.3.0). | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/entregas/v0.3.0/menu-lancador.png` | prova | 104,8 KiB | Captura do menu do lançador aberto na barra de tarefas. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/entregas/v0.3.0/shell-logado.png` | prova | 39,0 KiB | Captura do Shell de texto após logar com a senha de demonstração. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/entregas/v0.3.0/shell-texto.png` | prova | 25,4 KiB | Captura do Shell de texto (Ctrl+Alt+F2) pedindo usuário e senha. | Não — captura histórica de prova; não se edita, gera-se outra captura |
| `docs/entregas/v0.3.0/volta-grafico.png` | prova | 83,7 KiB | Captura da volta à tela gráfica com Ctrl+Alt+F1, sessão e janela preservadas. | Não — captura histórica de prova; não se edita, gera-se outra captura |

## Pasta `kernel/src/drivers/` — Drivers do kernel

Cada peça de hardware no seu módulo: tela, teclado, mouse, relógio RTC e serial. É a única parte que fala com portas de hardware. Não entra desenho de tela de usuário — isso é do shell, usando o motor daqui.

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `kernel/src/drivers/README.md` | documento | 2,0 KiB | Explica a pasta `kernel/src/drivers/` (drivers do kernel) e lista seus arquivos, apontando para o mapa completo do projeto. | Sim, à mão (documento vivo) |
| `kernel/src/drivers/mod.rs` | código | 6,0 KiB | Índice dos drivers do kernel e a entrada unificada: uma sondagem só entrega teclado e mouse juntos às telas. É a fronteira — a interface só fala com os drivers, nunca com portas de hardware direto. | Sim, à mão |
| `kernel/src/drivers/mouse.rs` | código | 9,2 KiB | Driver de mouse PS/2: acorda a porta auxiliar do controlador 8042 e interpreta os relatórios de 3 bytes (botões e deslocamentos), com posição, clique e arrasto para a interface. | Sim, à mão |
| `kernel/src/drivers/relogio.rs` | código | 6,5 KiB | Driver do relógio de hardware (RTC): lê data e hora reais do chip pelas portas 0x70/0x71, convertendo de BCD, uma vez por segundo para a barra de tarefas e a janela do relógio. | Sim, à mão |
| `kernel/src/drivers/serial.rs` | código | 3,7 KiB | Porta serial COM1 como diário de bordo: escreve marcos do boot (“login pronto”, “área de trabalho pronta”) no log do QEMU/painel, para provar de fora em que etapa o sistema está. Não aparece na tela do usuário. | Sim, à mão |
| `kernel/src/drivers/teclado.rs` | código | 10,6 KiB | Driver de teclado PS/2: fala com o controlador 8042 (portas 0x64/0x60) e traduz códigos de varredura em teclas de verdade — letras com Shift/Caps, dígitos, Enter, Backspace, Esc, F1/F2 e Ctrl/Alt. Leitura por sondagem nesta fase. | Sim, à mão |
| `kernel/src/drivers/tela.rs` | código | 50,2 KiB | A tela e o motor de desenho do ambiente gráfico: compõe cada cena num quadro reserva (backbuffer) e copia pronta para o framebuffer, sem piscar; formas arredondadas com borda suave (SDF), sombras, textos com as fontes pré-renderizadas e mistura de transparência. | Sim, à mão |

## Pasta `kernel/src/shell/` — Interface gráfica e console

Login, área de trabalho com janelas/barra e o Shell de texto. Entra o estado e o desenho das telas, usando os drivers. Não entra acesso direto a hardware nem programa separado.

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `kernel/src/shell/README.md` | documento | 1,5 KiB | Explica a pasta `kernel/src/shell/` (interface gráfica e console) e lista seus arquivos, apontando para o mapa completo do projeto. | Sim, à mão (documento vivo) |
| `kernel/src/shell/console.rs` | código | 7,4 KiB | O Shell de texto do Ctrl+Alt+F2: inicialmente só com login (usuário e senha), conforme o RF-11; Ctrl+Alt+F1 volta à tela gráfica preservando sessão e janelas. Comandos são entrega futura. | Sim, à mão |
| `kernel/src/shell/desktop.rs` | código | 19,1 KiB | A área de trabalho estilo KDE e o programa relógio em janela: papel de parede, barra de tarefas translúcida, menu do lançador, janela arrastável com minimizar/maximizar/fechar e relógio analógico + digital + data por extenso. | Sim, à mão |
| `kernel/src/shell/login.rs` | código | 10,1 KiB | A tela de login: fundo roxo desfocado, avatar circular com a logo real, nome do usuário, campo de senha com seta, links e ícones — layout idêntico ao Windows, arte própria. Valida a senha de demonstração pública desta fase. | Sim, à mão |
| `kernel/src/shell/mod.rs` | código | 6,5 KiB | Índice da interface gráfica (o “shell” do projeto lógico): reúne login, área de trabalho e console de texto, e guarda o estado compartilhado das telas. Hoje tudo roda dentro do kernel; processo separado é entrega futura. | Sim, à mão |

## Pasta `docs/livro/` — Bíblia do 4UOS

O livro completo do projeto em DOCX, com fonte editável, gerador, diagramas originais e prova de renderização. Entra o material do livro; não entra código do sistema.

| Arquivo | Tipo | Tamanho | O que é e para que serve | Editar à mão? |
|---|---|---|---|---|
| `docs/livro/README.md` | documento | 1,9 KiB | Explica o livro, os papéis de autoria, como regenerar e a citação ABNT. | Sim, à mão |
| `docs/livro/biblia-do-4uos.docx` | documento | 1140,1 KiB | A Bíblia do 4UOS pronta para ler: 54 páginas, 7 partes, 21 capítulos, ficha catalográfica, créditos e citação ABNT. | Não: regenerar com gerar-biblia.py |
| `docs/livro/biblia-do-4uos.pdf` | documento | 1271,7 KiB | A Bíblia do 4UOS em PDF, gerada do DOCX, pronta para ler em qualquer aparelho. | Não: regenerar do DOCX |
| `docs/livro/conteudo.py` | código | 53.1 KiB | Fonte editável do texto do livro, capítulo a capítulo. | Sim, à mão |
| `docs/livro/figuras/fig-bootinfo.png` | figura | 45.6 KiB | Diagrama original desenhado por script para o livro: bootinfo. | Não: regenerar com gerar-biblia.py |
| `docs/livro/figuras/fig-camadas.png` | figura | 56.9 KiB | Diagrama original desenhado por script para o livro: camadas. | Não: regenerar com gerar-biblia.py |
| `docs/livro/figuras/fig-desenho.png` | figura | 42.0 KiB | Diagrama original desenhado por script para o livro: desenho. | Não: regenerar com gerar-biblia.py |
| `docs/livro/figuras/fig-fluxo-boot.png` | figura | 52.9 KiB | Diagrama original desenhado por script para o livro: fluxo boot. | Não: regenerar com gerar-biblia.py |
| `docs/livro/figuras/fig-framebuffer.png` | figura | 45.4 KiB | Diagrama original desenhado por script para o livro: framebuffer. | Não: regenerar com gerar-biblia.py |
| `docs/livro/figuras/fig-janelas.png` | figura | 28.3 KiB | Diagrama original desenhado por script para o livro: janelas. | Não: regenerar com gerar-biblia.py |
| `docs/livro/figuras/fig-mapa.png` | figura | 42.9 KiB | Diagrama original desenhado por script para o livro: mapa. | Não: regenerar com gerar-biblia.py |
| `docs/livro/figuras/fig-memoria.png` | figura | 48.0 KiB | Diagrama original desenhado por script para o livro: memoria. | Não: regenerar com gerar-biblia.py |
| `docs/livro/figuras/fig-ps2.png` | figura | 53.0 KiB | Diagrama original desenhado por script para o livro: ps2. | Não: regenerar com gerar-biblia.py |
| `docs/livro/figuras/fig-tempo.png` | figura | 48.0 KiB | Diagrama original desenhado por script para o livro: tempo. | Não: regenerar com gerar-biblia.py |
| `docs/livro/gerar-biblia.py` | código | 28,1 KiB | Gerador documentado que monta o DOCX a partir do conteúdo e das figuras. | Sim, à mão |
| `docs/livro/prova/biblia-do-4uos.pdf` | documento | 1271,7 KiB | PDF de prova da renderização do livro para conferência visual. | Não: regenerar com gerar-biblia.py |
| `docs/livro/prova/pagina15-15.png` | figura | 117.6 KiB | Amostra de página interna usada na conferência visual. | Não: regenerar com gerar-biblia.py |

## Conferência de cobertura

Este mapa foi gerado a partir do inventário versionado e conferido por
script: cada caminho de `git ls-files` precisa aparecer neste documento.
Arquivo novo sem linha aqui é documentação incompleta — pela regra do
criador, quem cria arquivo documenta a pasta e o arquivo na mesma entrega.
