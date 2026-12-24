# `kernel/src/` — Código-fonte do kernel

O maestro (`main.rs`), a animação continuada, o tempo (TSC) e as subpastas de drivers e interface. Entra código Rust `no_std` bare-metal. Não entra asset nem script.

## Arquivos desta pasta

- [`README.md`](README.md) — Explica a pasta `kernel/src/` (código-fonte do kernel) e lista seus arquivos, apontando para o mapa completo do projeto. *(tipo: documento)*
- [`animacao.rs`](animacao.rs) — Continua a animação real da logo no kernel sem piscar: decodifica os frames em silêncio até o ponto em que o bootloader entregou e desenha do frame seguinte. *(tipo: código)*
- [`main.rs`](main.rs) — O maestro do kernel: recebe o `BootInfo`, continua a abertura animada, alterna o modo detalhado com Esc, faz o fade para o login, roda o laço principal entregando teclado/mouse às telas e alterna o Shell com Ctrl+Alt+F2/F1. *(tipo: código)*
- [`tempo.rs`](tempo.rs) — Tempo sem firmware: lê o contador do processador (TSC) e descobre sua frequência via CPUID para esperar milissegundos e dar ritmo à animação e às telas. *(tipo: código)*

## Subpastas

- [`drivers/`](drivers/) — Drivers do kernel: Cada peça de hardware no seu módulo: tela, teclado, mouse, relógio RTC e serial.
- [`shell/`](shell/) — Interface gráfica e console: Login, área de trabalho com janelas/barra e o Shell de texto.

Mapa completo, com cada pasta e cada arquivo do projeto: [docs/manual/09-mapa-do-projeto.md](../../docs/manual/09-mapa-do-projeto.md).
