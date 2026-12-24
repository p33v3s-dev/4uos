# v0.3.0 — Ambiente gráfico

Entrega local para o criador testar no painel e decidir publicar.
O criador pediu para continuar o kernel rumo ao ambiente gráfico, então
esta entrega antecipa, em forma de demonstração funcional, peças que o
planejamento previa para v0.4.0–v0.7.0 — sem fingir que estão prontas:
senha com hash (D-02), interrupções e processo separado continuam
pendentes nas suas entregas.

## O que funciona

1. **Abertura → login**: o kernel continua a animação sem piscar por
   alguns segundos e faz fade suave para a tela de login.
2. **Login idêntico ao Windows no layout**, arte própria: fundo roxo
   desfocado com ondas, avatar circular com a logo real (cauda inteira),
   nome do usuário, campo de senha branco arredondado com seta,
   "Esqueci minha senha", "Opções de entrada" e ícones de
   acessibilidade/rede/energia no canto inferior direito.
   Senha de **demonstração pública: `4uos`** (mostrada na tela).
   Digitar mostra bolinhas, Backspace apaga, Enter ou clique na seta
   entra; senha errada treme o campo e mostra a dica. Esc alterna o
   modo detalhado sem perder o que foi digitado.
3. **Mouse PS/2** com cursor desenhado, clique e arrasto. Clique rápido
   durante redesenho não se perde (fila de clique no driver).
4. **Área de trabalho estilo KDE**: papel de parede roxo com ondas,
   ícone do relógio, barra de tarefas translúcida com lançador (menu
   com usuário e programa), ícone do programa, botão da janela aberta
   e relógio/data à direita atualizando pelo RTC.
5. **Programa relógio em janela**: analógico com ponteiro de segundos
   suave, digital com segundos e data por extenso em português.
   Arrastável pela barra de título, minimizar, maximizar/restaurar e
   fechar no X; reabre pelo ícone, pela barra ou pelo menu.
6. **Shell de texto (RF-11)**: Ctrl+Alt+F2 abre o console só com login
   (qualquer usuário, senha `4uos`), Ctrl+Alt+F1 volta à tela gráfica
   exatamente como estava — sessão e janela preservadas.

## Como foi construído

- Tudo Rust `no_std`, `unsafe` mínimo e justificado, código documentado
  em português. Módulos conforme o projeto lógico: `kernel/src/drivers/`
  (tela, teclado, mouse, relógio RTC, serial) e `kernel/src/shell/`
  (login, desktop, console).
- Motor de desenho próprio com quadro reserva (backbuffer): a cena é
  composta fora da tela e apresentada de uma vez, sem piscar. Formas
  com cantos arredondados e bordas suaves (SDF), sombras translúcidas,
  fontes proporcionais pré-renderizadas com anti-aliasing e avatar da
  arte real — assets gerados por `scripts/gerar-assets.py`.
- Teclado PS/2 completo o suficiente (Shift, Caps, Ctrl/Alt, F1/F2),
  mouse PS/2 por sondagem, RTC lido direto do chip (portas 0x70/0x71),
  TSC para ritmos e fade. Log de diagnóstico na serial.

## Limites honestos

- Senha é demonstração pública; validação com hash é a v0.5.0 (D-02).
- O relógio ainda roda dentro do kernel; processo separado via
  chamadas de sistema é a v0.7.0. Interrupções (IRQ) idem: entrada por
  sondagem nesta entrega.
- Quadro reserva cobre até 1920x1080; telas maiores mostram a cena no
  canto superior esquerdo.
- Em emulação sem KVM o redesenho é mais lento que no hardware real;
  o ponteiro de segundos redesenha 4x por segundo por isso.
- "Esqueci minha senha"/"Opções de entrada" e ícones do login são
  visuais nesta entrega (sem ação), como no layout do conceito.

## Prova (QEMU+OVMF, ISO como CD-ROM, teclas/mouse pelo monitor)

- [abertura.png](abertura.png) — abertura animada no kernel.
- [login.png](login.png) — tela de login.
- [login-senha.png](login-senha.png) — senha digitada (bolinhas).
- [area-de-trabalho.png](area-de-trabalho.png) — desktop com relógio aberto.
- [janela-movida.png](janela-movida.png) — janela arrastada pelo mouse.
- [menu-lancador.png](menu-lancador.png) — menu do lançador aberto.
- [shell-texto.png](shell-texto.png) e [shell-logado.png](shell-logado.png) — Shell Ctrl+Alt+F2 com login.
- [volta-grafico.png](volta-grafico.png) — Ctrl+Alt+F1 de volta, janela preservada.
- Serial: `login pronto` → `area de trabalho pronta` → clique/arrasto →
  `shell de texto (Ctrl+Alt+F2)`.
