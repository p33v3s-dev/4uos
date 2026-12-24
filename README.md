# 4UOS

**4UOS** pronuncia-se *for-you-OS* — “para você” em inglês, em estilo código (4 = *for*, U = *you*), no padrão macOS/iOS.

Um sistema operacional construído do zero, peça por peça, documentado de forma didática, para o criador entender como tudo funciona nos mínimos detalhes — do primeiro byte que o processador executa até um programa rodando sobre o sistema.

> Projeto de aprendizagem do [P33V3S](https://github.com/p33v3s-dev/p33v3s). Não é um produto para vender.

![Área de trabalho do 4UOS no QEMU](docs/telas/05-area-de-trabalho.png)

## Como é o sistema

Capturas reais do 4UOS rodando no QEMU+OVMF, na ordem em que
aparecem ao ligar. Galeria completa com legendas em
[docs/telas/](docs/telas/README.md).

### Abertura animada

A logo animada roda desde o bootloader e o kernel continua a
animação sem a tela piscar, igual ao Windows. Sem círculo de
carregamento. **Esc** mostra o modo detalhado com as mensagens do
boot (Ctrl+Alt+Del não serve: reinicia a máquina ou entra na BIOS).

![Abertura animada](docs/telas/01-abertura-animada.png)

![Modo detalhado com Esc](docs/telas/02-modo-detalhado-esc.png)

### Login

Idêntico ao Windows no layout, com arte e cores próprias.

> **Para testar:** na tela de login o usuário já vem preenchido
> (**Usuário**) e a senha de demonstração pública é **`4uos`** —
> digite e aperte Enter ou clique na seta. No Shell de texto
> (Ctrl+Alt+F2), qualquer nome de usuário com a senha **`4uos`**.
> É senha de demonstração, mostrada na própria tela de propósito:
> não protege nada; senha de verdade, guardada como hash, é
> entrega futura.

![Tela de login](docs/telas/03-login.png)

![Digitando a senha](docs/telas/04-login-senha.png)

### Área de trabalho e programa relógio

Ambiente gráfico estilo KDE: barra de tarefas com lançador, botões
das janelas abertas e relógio/data. A janela do relógio é
arrastável, minimiza, maximiza, fecha e reabre pelo ícone, pela
barra ou pelo menu.

![Área de trabalho](docs/telas/05-area-de-trabalho.png)

![Janela do relógio](docs/telas/06-janela-do-relogio.png)

![Menu do lançador](docs/telas/07-menu-lancador.png)

### Shell de texto

**Ctrl+Alt+F2** abre o console de texto (nesta fase, só com login) a
partir do login ou da área de trabalho; **Ctrl+Alt+F1** volta à tela
gráfica exatamente como estava.

![Shell de texto](docs/telas/08-shell-texto.png)

![Shell após o login](docs/telas/09-shell-logado.png)

## O que ele faz, o que não faz e as limitações

**Faz hoje (v0.3.0):** liga por UEFI com bootloader próprio;
abertura animada que o kernel continua sem piscar; modo detalhado
com Esc; login com senha de demonstração; área de trabalho estilo
KDE com barra de tarefas e menu; programa relógio em janela
arrastável; mouse e teclado PS/2; relógio de hardware (RTC);
Shell de texto alternável; ISO testável em máquina virtual em toda
release.

**Não foi projetado para fazer** (requisitos inversos, de
propósito): não é produto para vender, é aprendizagem; não é o
futuro sistema baseado em FreeBSD; não busca compatibilidade com
Windows/Linux/FreeBSD nem roda programas deles; não é para uso
diário nem guardar arquivos; não suporta hardware variado (sem
rede, Wi-Fi, USB, GPU ou som); não usa Ctrl+Alt+Del; nunca guarda
senha em texto puro.

**Limitações atuais:** senha de demonstração pública sem proteção
real; links/ícones do login apenas visuais; relógio ainda dentro
do kernel (processo separado é futuro); Shell só com login, sem
comandos; entrada por sondagem, sem interrupções; kernel ainda não
gerencia memória; sem rede/USB/disco; resolução até 1920×1080; só
UEFI x86-64 com Secure Boot desligado; alvo é máquina virtual,
hardware real não testado; emulação sem KVM é mais lenta.

Detalhe completo, com o porquê e o futuro de cada item, no
[capítulo 08 do manual](docs/manual/08-limitacoes-escopo-e-requisitos.md).

## Requisitos

- **Funcionais (RF-01 a RF-11):** boot UEFI, abertura animada, Esc
  detalhado, login, validação de senha, janelas, barra de tarefas,
  relógio, PS/2, kernel com memória/interrupções/processos e Shell
  alternável — com o estado de cada um na v0.3.0 no
  [capítulo 08 do manual](docs/manual/08-limitacoes-escopo-e-requisitos.md#requisitos-funcionais-rf--estado-na-v030)
  e a fonte aprovada na
  [etapa 3 — Requisitos](docs/etapas/etapa-03-requisitos.md).
- **Não funcionais (RNF-01 a RNF-06):** tudo em Rust `no_std`,
  `unsafe` mínimo justificado, segurança sem senha em texto puro e
  sem material de terceiros, didático em português, entregas
  pequenas verificáveis com rollback, visual familiar com
  identidade própria — ver
  [capítulo 08](docs/manual/08-limitacoes-escopo-e-requisitos.md#requisitos-não-funcionais-rnf).
- **Inversos (não-objetivos/fora de escopo):** a lista do que o
  4UOS deliberadamente não é e não faz, acima e no
  [capítulo 08](docs/manual/08-limitacoes-escopo-e-requisitos.md#o-que-o-4uos-não-foi-projetado-para-fazer).

## Experiência definida

1. Tela de abertura com a logo animada do P33V3S, sem círculo de carregamento.
2. **Esc** durante a abertura alterna o modo detalhado, com mensagens do que está acontecendo (Esc foi escolhido pelo criador porque Ctrl+Alt+Del reinicia a máquina ou entra na BIOS).
3. Tela de login idêntica à do Windows no layout, com arte e cores próprias.
4. Área de trabalho com janelas e barra de tarefas parecida com a do KDE, começando pelo programa relógio.
5. **Ctrl+Alt+F2** abre o Shell (console de texto, inicialmente só com login) e **Ctrl+Alt+F1** volta à tela gráfica.

## Direção técnica

- x86-64, UEFI, bootloader próprio, framebuffer GOP.
- **Tudo em Rust `no_std`** — bootloader, kernel, drivers e programas; `unsafe` mínimo, justificado e comentado.
- QEMU + OVMF como bancada de testes; PS/2 e RTC para entrada e relógio.
- Licença BSD 2-Clause.

## Manual completo

Documentação completa em português, para qualquer pessoa — mesmo
leiga — compreender como o sistema funciona a fundo, e o
código-fonte comentado passo a passo no mesmo espírito:

- [Manual do 4UOS — índice](docs/manual/README.md)
- 📖 Bíblia do 4UOS: [PDF](docs/livro/biblia-do-4uos.pdf) · [DOCX](docs/livro/biblia-do-4uos.docx) — livro completo e original — criação e direção de Carlos Bezerra Vilela, criador e fundador do P33V3S e do 4UOS; autoria técnica e redação de P33V3S, agente de IA — 1ª edição, Brasil, 24 de dezembro de 2026, ensinando passo a passo como o sistema funciona e como criar o seu; fonte e gerador em [docs/livro/](docs/livro/README.md)

  **Como citar (ABNT NBR 6023):**

  > VILELA, Carlos Bezerra; P33V3S. **Bíblia do 4UOS**: como um sistema operacional funciona e como criar o seu do zero / criação e direção de Carlos Bezerra Vilela; autoria técnica e redação de P33V3S, agente de IA. 1. ed. Brasil: Projeto P33V3S, 2026. Disponível em: https://github.com/p33v3s-dev/4uos/blob/main/docs/livro/biblia-do-4uos.pdf. Acesso em: [data].

- [00 — Visão geral: o que é cada peça](docs/manual/00-visao-geral.md)
- [01 — Como usar](docs/manual/01-como-usar.md)
- [02 — Como compilar do zero](docs/manual/02-como-compilar.md)
- [03 — Como criar a ISO e testar](docs/manual/03-como-criar-a-iso-e-testar.md)
- [04 — Arquitetura a fundo](docs/manual/04-arquitetura-a-fundo.md)
- [05 — Guia do código-fonte](docs/manual/05-guia-do-codigo-fonte.md)
- [06 — Glossário](docs/manual/06-glossario.md)
- [07 — Problemas comuns](docs/manual/07-problemas-comuns.md)
- [08 — Limitações, escopo e requisitos](docs/manual/08-limitacoes-escopo-e-requisitos.md)
- [09 — Mapa do projeto: cada pasta e cada arquivo](docs/manual/09-mapa-do-projeto.md)
- [Galeria de telas](docs/telas/README.md)

E a **documentação do código-fonte** mora no próprio código: cada
arquivo Rust e cada script é comentado passo a passo em português —
o que cada comando faz, para que serve cada conjunto de comandos e
por que nesta ordem. Comece por
[`bootloader/src/main.rs`](bootloader/src/main.rs) (a abertura e a
entrega ao kernel), [`comum/src/lib.rs`](comum/src/lib.rs) (o
contrato BootInfo) e [`kernel/src/main.rs`](kernel/src/main.rs) (o
kernel assumindo), com o mapa completo no
[capítulo 05 do manual](docs/manual/05-guia-do-codigo-fonte.md).

## Documentação do projeto

Seguimos a metodologia de 12 etapas do P33V3S:

- [Etapa 1 — Ideia e objetivo](docs/etapas/etapa-01-ideia-e-objetivo.md)
- [Etapa 2 — Pesquisa com evidências](docs/etapas/etapa-02-pesquisa.md)
- [Etapa 3 — Requisitos](docs/etapas/etapa-03-requisitos.md)
- [Etapa 4 — Projeto conceitual](docs/etapas/etapa-04-projeto-conceitual.md)
- [Etapa 5 — Projeto lógico](docs/etapas/etapa-05-projeto-logico.md)
- [Etapa 6 — Projeto físico](docs/etapas/etapa-06-projeto-fisico.md)
- [Etapa 7 — Planejamento](docs/etapas/etapa-07-planejamento.md)

## Como testar

Toda release tem uma ISO bootável UEFI anexada para testar em casa numa máquina virtual (VirtualBox, VMware ou QEMU). Passo a passo em [docs/como-testar.md](docs/como-testar.md) e, com ainda mais detalhe, no [capítulo 03 do manual](docs/manual/03-como-criar-a-iso-e-testar.md).

## Estado

Etapas 1–7 aprovadas. Entrega atual: **v0.3.0 — Ambiente gráfico** — abertura animada sem piscar, fade para o login idêntico ao Windows no layout (senha de demonstração `4uos`), área de trabalho estilo KDE com barra de tarefas, janela do programa relógio arrastável, mouse PS/2, RTC e Shell de texto com Ctrl+Alt+F2/F1, testado no QEMU+OVMF. Detalhes em [docs/entregas/v0.3.0/ambiente-grafico.md](docs/entregas/v0.3.0/ambiente-grafico.md) e nas entregas anteriores em `docs/entregas/`.

![Boot animado do 4UOS no QEMU](docs/entregas/v0.1.0/boot-animado.gif)

## Créditos e citação

Crédito honesto, sem inflar nem apagar o papel de ninguém:

- **Criação e direção: Carlos Bezerra Vilela**, criador e fundador do
  P33V3S e do 4UOS. A ideia, a direção, as decisões, os critérios de
  qualidade, os testes e as aprovações são dele. Sem essa direção, não
  existiria projeto — nem livro.
- **Autoria técnica e redação: P33V3S, agente de IA.** Escreveu o código
  do sistema, a documentação e a Bíblia do 4UOS, sob a direção do
  criador, que revisou, testou e aprovou antes de cada publicação.

Dizer que o criador escreveu o código seria falso; dizer que a IA criou
o projeto sozinha também seria. O 4UOS é um estudo de como uma pessoa
dirigindo com critério e uma IA executando com transparência podem
construir — e ensinar — um sistema operacional do zero.

- **Projeto 4UOS:** criado em dezembro de 2026 (ideia em 22 de dezembro;
  nome, conceito e repositório em 23 de dezembro de 2026), no Brasil.
- **Bíblia do 4UOS:** 1ª edição, Brasil, 24 de dezembro de 2026 —
  [PDF](docs/livro/biblia-do-4uos.pdf) ·
  [DOCX](docs/livro/biblia-do-4uos.docx), com fonte e gerador em
  [docs/livro/](docs/livro/README.md).

**Como citar a Bíblia do 4UOS (ABNT NBR 6023)** — troque `[data]` pela
data do seu acesso (ex.: `Acesso em: 24 dez. 2026.`):

> VILELA, Carlos Bezerra; P33V3S. **Bíblia do 4UOS**: como um sistema operacional funciona e como criar o seu do zero / criação e direção de Carlos Bezerra Vilela; autoria técnica e redação de P33V3S, agente de IA. 1. ed. Brasil: Projeto P33V3S, 2026. Disponível em: https://github.com/p33v3s-dev/4uos/blob/main/docs/livro/biblia-do-4uos.pdf. Acesso em: [data].

## Licença

[BSD 2-Clause](LICENSE).
