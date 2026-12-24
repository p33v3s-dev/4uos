# Manual do 4UOS

Bem-vindo ao manual completo do **4UOS** (*for-you-OS*, “para você”) — um
sistema operacional construído do zero, peça por peça, em Rust, como
projeto de aprendizagem do [P33V3S](https://github.com/p33v3s-dev/p33v3s).
Não é um produto para vender: é um sistema feito para ser entendido nos
mínimos detalhes, do primeiro byte que o processador executa até a janela
do relógio aberta na área de trabalho.

Este manual foi escrito para **pessoa leiga**: não assume que você sabe
programar, nem que sabe o que é um kernel. Cada termo técnico é explicado
na primeira vez que aparece, com analogias do dia a dia, e tudo está
reunido de novo no [glossário](06-glossario.md). Ao mesmo tempo, ele é
fiel ao código de verdade: cada comportamento descrito aqui existe na
versão atual (**v0.3.0 — Ambiente gráfico**) e pode ser conferido no
código-fonte, que é comentado em português justamente para ensinar.

## Para quem é este manual

- **Para quem só quer ver o sistema funcionando** numa máquina virtual,
  sem compilar nada: comece pelo capítulo
  [01 — Como usar](01-como-usar.md) e pelo guia rápido
  [como testar](../como-testar.md).
- **Para quem quer entender o que é um sistema operacional** e como as
  peças se encaixam: leia o [00 — Visão geral](00-visao-geral.md).
- **Para quem quer compilar o sistema do zero** no próprio computador:
  siga os capítulos [02 — Como compilar](02-como-compilar.md) e
  [03 — Como criar a ISO e testar](03-como-criar-a-iso-e-testar.md),
  que explicam cada comando e cada opção, um por um.
- **Para quem quer mergulhar no funcionamento interno**: os capítulos
  [04 — Arquitetura a fundo](04-arquitetura-a-fundo.md) e
  [05 — Guia do código-fonte](05-guia-do-codigo-fonte.md) contam o boot
  quadro a quadro e mostram onde cada coisa mora no código.
- **Para quem travou em algum problema**: o capítulo
  [07 — Problemas comuns](07-problemas-comuns.md) é o pronto-socorro.

## Ordem de leitura recomendada

Se for a sua primeira vez, leia nesta ordem — cada capítulo usa o que o
anterior explicou:

| # | Capítulo | O que você aprende |
|---|---|---|
| 00 | [Visão geral](00-visao-geral.md) | O que é um sistema operacional, peça por peça, e o que o 4UOS já faz (e o que ainda não faz) |
| 01 | [Como usar](01-como-usar.md) | Ligar, tela de abertura, Esc, login, área de trabalho, janela do relógio, Shell de texto, desligar |
| 02 | [Como compilar](02-como-compilar.md) | Instalar as ferramentas e compilar bootloader e kernel do zero, comando por comando |
| 03 | [Como criar a ISO e testar](03-como-criar-a-iso-e-testar.md) | Os scripts explicados, gerar a ISO, conferir o SHA256 e rodar no QEMU/VirtualBox/VMware |
| 04 | [Arquitetura a fundo](04-arquitetura-a-fundo.md) | O boot quadro a quadro, o contrato BootInfo, memória, tela, animação, teclado, mouse, relógio |
| 05 | [Guia do código-fonte](05-guia-do-codigo-fonte.md) | Mapa das pastas e arquivos, ordem de leitura e os conjuntos de comandos que só fazem sentido juntos |
| 06 | [Glossário](06-glossario.md) | Todos os termos técnicos em português claro |
| 07 | [Problemas comuns](07-problemas-comuns.md) | Tela preta, Secure Boot, SHA diferente, ferramenta faltando e outras dores conhecidas |
| 08 | [Limitações, escopo e requisitos](08-limitacoes-escopo-e-requisitos.md) | Login e senha para testar, o que o sistema faz, o que não foi projetado para fazer, limitações e requisitos RF/RNF/inversos |
| 09 | [Mapa do projeto](09-mapa-do-projeto.md) | Para que serve cada pasta e o que é cada arquivo do projeto, sem exceção: tipo, origem e se pode editar à mão |

## Mapa rápido do sistema

```mermaid
flowchart TB
    firmware["Firmware UEFI<br/>(o programa da placa-mãe)"]
    boot["Bootloader<br/>(acende a abertura animada<br/>e carrega o kernel)"]
    kernel["Kernel<br/>(o coração: manda na máquina<br/>sem ajuda do firmware)"]
    drivers["Drivers<br/>(tela, teclado, mouse,<br/>relógio, serial)"]
    shell["Ambiente gráfico<br/>(login, área de trabalho,<br/>janelas, barra de tarefas)"]
    relogio["Programa relógio<br/>(hoje dentro do kernel;<br/>processo separado no futuro)"]
    pessoa["Você<br/>(teclado e mouse)"]

    firmware -->|"carrega e executa"| boot
    boot -->|"entrega o BootInfo<br/>e sai de cena"| kernel
    kernel --> drivers
    kernel --> shell
    shell --> relogio
    pessoa -->|"senha, cliques"| shell
    drivers -->|"pixels na tela"| pessoa
```

Em uma frase: o **firmware** acorda a máquina e chama o **bootloader**;
o bootloader acende a tela de abertura animada, carrega o **kernel** e
entrega o controle a ele sem a tela piscar; o kernel continua a animação,
mostra o **login**, abre a **área de trabalho** e conversa com o hardware
através dos **drivers**. Tudo em Rust `no_std` — ou seja, sem sistema
operacional por baixo ajudando, porque o sistema operacional é ele.

## O que você vai ver ao ligar (v0.3.0)

1. **Abertura animada** com a logo do P33V3S e a luz passando pelo rabo
   orbital, sem círculo de carregamento. **Esc** alterna o modo detalhado
   (as mensagens reais do boot); Esc de novo volta.
2. **Login** com layout idêntico ao do Windows, mas arte e cores próprias.
   A senha desta versão é de **demonstração pública: `4uos`** — está
   escrita na própria tela, de propósito.
3. **Área de trabalho** estilo KDE: papel de parede roxo, barra de tarefas
   translúcida, menu do lançador e a **janela do relógio** (analógico +
   digital + data por extenso), que dá para arrastar, minimizar,
   maximizar e fechar.
4. **Shell de texto** com **Ctrl+Alt+F2** (inicialmente só com login) e
   **Ctrl+Alt+F1** para voltar à tela gráfica exatamente como estava.

![Área de trabalho do 4UOS v0.3.0, com a janela do relógio aberta](../entregas/v0.3.0/area-de-trabalho.png)

*Tela real do 4UOS v0.3.0 rodando no QEMU (emulador de PC) com firmware
UEFI OVMF — é exatamente isto que aparece ao entrar com a senha `4uos`.*

## Outros documentos do projeto

- [README do projeto](../../README.md) — apresentação e estado atual.
- [Como testar em casa](../como-testar.md) — baixar a ISO da release e
  rodar numa máquina virtual, passo a passo curto.
- [Etapas do projeto](../etapas/etapa-01-ideia-e-objetivo.md) — ideia,
  pesquisa, requisitos, projetos conceitual/lógico/físico e planejamento,
  na metodologia de 12 etapas do P33V3S.
- [Entregas](../entregas/v0.3.0/ambiente-grafico.md) — o que cada versão
  entregou, com telas reais de prova: v0.1.2 (Esc detalhado), v0.2.0
  (kernel assume) e v0.3.0 (ambiente gráfico).

> **Honestidade do projeto:** o 4UOS é um sistema de aprendizagem, ainda
> no começo. A senha é de demonstração, o relógio ainda roda dentro do
> kernel, não há rede, USB nem disco, e o alvo é máquina virtual primeiro.
> O capítulo [00 — Visão geral](00-visao-geral.md) lista tudo isso sem
> maquiagem, e o [04 — Arquitetura a fundo](04-arquitetura-a-fundo.md)
> mostra os próximos passos planejados.
