# v0.1.2 — Esc alterna o modo detalhado

Durante a tela de abertura, apertar **Esc** alterna para o modo
detalhado — as mensagens reais do boot, alinhadas à esquerda como o log
do Linux — e **Esc** de novo volta para a abertura animada.

## Por que Esc, e não Ctrl+Alt+Del

Decisão do criador (2026-12-23): Ctrl+Alt+Del reinicia a máquina ou
entra na BIOS, então não serve para só olhar os detalhes. Esc é a tecla
que sistemas de verdade usam para isso durante o boot. A dica no rodapé
da abertura virou "Pressione Esc para ver os detalhes", e a decisão
aberta D-01 foi encerrada: comportamento pós-login fica para a v0.5.0,
sem essa combinação.

## Como funciona por dentro

- O bootloader lê o teclado pelo **Simple Text Input** do UEFI — o
  teclado oficial do firmware, disponível antes de existir driver
  nosso. A tecla Esc chega com código de varredura `0x17` (SCAN_ESC).
- A leitura é por sondagem (polling) em fatias de 5 ms durante a espera
  de cada frame: a animação nunca para para esperar tecla, e o Esc
  responde na hora.
- Ao abrir o modo detalhado, há uma espera curta drenando a fila de
  teclas, para o mesmo aperto (ou a repetição ao segurar) não fechar a
  tela imediatamente. O mesmo cuidado vale ao voltar.
- As mensagens são as etapas reais que já aconteceram neste boot:
  firmware carregou o bootloader, tela GOP aberta, memória do boot
  preparada, animação carregada, teclado lido — e o aviso de que o
  kernel será inicializado na próxima etapa (v0.2.0).
- Os textos do modo detalhado são máscaras alpha pré-renderizadas em
  fonte suave (`scripts/gerar-assets.py`), como o restante da tela:
  arte real, nada de desenho quadrado por código. A animação da logo
  continua a mesma, intacta.

## Prova no QEMU+OVMF

Capturas reais da ISO v0.1.2 bootando como CD-ROM, com Esc enviado pelo
monitor do QEMU:

- [`abertura-esc.png`](abertura-esc.png) — abertura animada com a dica
  "Pressione Esc para ver os detalhes".
- [`modo-detalhado.png`](modo-detalhado.png) — após o Esc: mensagens
  do boot.
- [`volta-abertura.png`](volta-abertura.png) — após o segundo Esc:
  de volta à abertura animada.

## Limitações honestas

- As mensagens são fixas porque, nesta entrega, as etapas do boot são
  sempre as mesmas; quando o kernel assumir (v0.2.0), o modo detalhado
  passa a mostrar o log vivo da inicialização.
- Voltar do modo detalhado recomeça o ciclo da animação do primeiro
  frame; a continuidade sem piscar de verdade chega com o kernel
  mantendo a animação via `BootInfo`.
