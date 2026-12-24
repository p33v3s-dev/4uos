# `kernel/src/drivers/` — Drivers do kernel

Cada peça de hardware no seu módulo: tela, teclado, mouse, relógio RTC e serial. É a única parte que fala com portas de hardware. Não entra desenho de tela de usuário — isso é do shell, usando o motor daqui.

## Arquivos desta pasta

- [`README.md`](README.md) — Explica a pasta `kernel/src/drivers/` (drivers do kernel) e lista seus arquivos, apontando para o mapa completo do projeto. *(tipo: documento)*
- [`mod.rs`](mod.rs) — Índice dos drivers do kernel e a entrada unificada: uma sondagem só entrega teclado e mouse juntos às telas. *(tipo: código)*
- [`mouse.rs`](mouse.rs) — Driver de mouse PS/2: acorda a porta auxiliar do controlador 8042 e interpreta os relatórios de 3 bytes (botões e deslocamentos), com posição, clique e arrasto para a interface. *(tipo: código)*
- [`relogio.rs`](relogio.rs) — Driver do relógio de hardware (RTC): lê data e hora reais do chip pelas portas 0x70/0x71, convertendo de BCD, uma vez por segundo para a barra de tarefas e a janela do relógio. *(tipo: código)*
- [`serial.rs`](serial.rs) — Porta serial COM1 como diário de bordo: escreve marcos do boot (“login pronto”, “área de trabalho pronta”) no log do QEMU/painel, para provar de fora em que etapa o sistema está. *(tipo: código)*
- [`teclado.rs`](teclado.rs) — Driver de teclado PS/2: fala com o controlador 8042 (portas 0x64/0x60) e traduz códigos de varredura em teclas de verdade — letras com Shift/Caps, dígitos, Enter, Backspace, Esc, F1/F2 e Ctrl/Alt. *(tipo: código)*
- [`tela.rs`](tela.rs) — A tela e o motor de desenho do ambiente gráfico: compõe cada cena num quadro reserva (backbuffer) e copia pronta para o framebuffer, sem piscar; formas arredondadas com borda suave (SDF), sombras, textos com as fontes pré-renderizadas e mistura de transparência. *(tipo: código)*

Mapa completo, com cada pasta e cada arquivo do projeto: [docs/manual/09-mapa-do-projeto.md](../../../docs/manual/09-mapa-do-projeto.md).
