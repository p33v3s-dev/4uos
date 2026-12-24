# v0.2.0 — Kernel assume

Entrega de 24 de dezembro de 2026. O bootloader deixa de ser o sistema
inteiro: ele acende a abertura, carrega o kernel, entrega o controle e
sai de cena. O kernel continua a mesma animação, sem piscar, já sem
firmware nenhum por baixo.

## O que acontece ao ligar, passo a passo

1. O firmware UEFI carrega o bootloader (`EFI/BOOT/BOOTX64.EFI`).
2. O bootloader lê o kernel (`EFI/BOOT/KERNEL.ELF`) da mesma partição,
   interpreta o ELF e copia cada segmento para o endereço físico que
   ele pede (a partir de 64 MiB).
3. Acende a tela de abertura idêntica ao conceito e toca os primeiros
   24 frames da animação real. Esc aqui mostra o modo detalhado do
   bootloader.
4. Monta o `BootInfo` (crate `comum/`): framebuffer aceso, estado da
   animação (frame atual e posição da logo), mapa de memória traduzido
   e hora do RTC. Reserva uma pilha própria para o kernel.
5. Sai dos boot services (`ExitBootServices`, no laço que a
   especificação exige) e salta para o `_start` do kernel.
6. O kernel confere a assinatura do `BootInfo`, decodifica a animação
   em silêncio até o frame que está na tela e desenha o frame
   seguinte: continuidade perfeita, sem tela preta, sem piscar, igual
   ao Windows.
7. Esc agora mostra o modo detalhado **do kernel**, com dados reais:
   resolução herdada, frame da entrega, regiões e MiB de memória,
   hora do RTC. Teclado lido direto do PS/2 e tempo pelo TSC — o
   firmware não ajuda mais.

## Arquitetura desta entrega

| Peça | Onde | Papel |
|---|---|---|
| Contrato | `comum/src/lib.rs` | `BootInfo`, `EstadoAnimacao`, `RegiaoMemoria`, `HoraBoot` em `repr(C)`, compartilhados pelos dois programas |
| Bootloader | `bootloader/src/main.rs` | GOP, animação, Esc, leitura do kernel via SimpleFileSystem, ELF, mapa de memória, RTC, `ExitBootServices`, salto com pilha nova |
| Kernel | `kernel/src/main.rs` | Entrada, loop da abertura, modo detalhado com mensagens reais |
| Tela | `kernel/src/tela.rs` | Framebuffer herdado, frame da logo bilinear, fonte suave (atlas de glifos) |
| Animação | `kernel/src/animacao.rs` | Retoma do frame da entrega decodificando em silêncio; mesmos assets do bootloader |
| Teclado | `kernel/src/teclado.rs` | PS/2 por sondagem (portas 0x64/0x60), Esc = scancode 0x01 |
| Tempo | `kernel/src/tempo.rs` | TSC + CPUID para o ritmo dos frames, sem firmware |
| Ligação | `kernel/linker.ld` | Kernel em endereços físicos a partir de 64 MiB, segmentos por página |

Tudo em Rust `no_std`, `unsafe` mínimo e justificado, código
documentado didaticamente em português. Log de diagnóstico do boot na
porta serial (visível no QEMU com `-serial`), sem aparecer na tela.

## Prova (QEMU + OVMF, ISO como CD-ROM)

- Sequência de frames durante a transição (`transicao-1..6.png`):
  todos distintos, nenhum preto — a animação anda e não pisca na
  passagem bootloader → kernel.
- `abertura-kernel.png`: abertura animada já sob o kernel.
- `detalhado-kernel.png`: Esc depois da entrega mostra as mensagens
  do kernel (boot services encerrados, 1280x800, frame 23, mapa de
  memória, MiB livres, RTC, PS/2 + TSC).
- `volta-abertura.png`: Esc de novo volta à abertura animada.
- Serial do boot: `kernel carregado` e `saindo dos boot services`.

## Limites honestos

- Em emulação sem KVM, desenhar cada frame é lento: o ciclo da
  animação passa dos 5 s originais no QEMU. Em hardware real ou com
  aceleração, o ritmo é o do GIF.
- Teclado por sondagem e tempo por TSC são o mínimo didático;
  interrupções, PIT/APIC e driver completo vêm na v0.4.0.
- O kernel ainda não gerencia memória: ele lê o mapa e mostra os
  números. Alocador e paginação são entregas futuras.
- A ISO cresceu para ~12,4 MiB: bootloader e kernel carregam, cada
  um, os assets da animação. Enxugar isso é otimização futura.
