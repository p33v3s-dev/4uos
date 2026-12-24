# Changelog

Todas as mudanças relevantes do 4UOS são registradas aqui, no formato
[Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/), e o projeto
segue [Versionamento Semântico](https://semver.org/lang/pt-BR/).

## [Não lançado]

### Adicionado
- Autoria e citação da Bíblia do 4UOS: capa e folha de rosto com papéis claros (criação e direção de Carlos Bezerra Vilela, criador e fundador; autoria técnica e redação de P33V3S, agente de IA), 1ª edição, Brasil, 24 de dezembro de 2026, ficha catalográfica, nota de créditos transparente e referência ABNT NBR 6023 no livro e nos READMEs.
- Bíblia do 4UOS em DOCX (`docs/livro/biblia-do-4uos.docx`): livro original de 54 páginas, 7 partes e 21 capítulos, diagramas inéditos, exercícios e glossário, ensinando como o sistema funciona e como replicar/criar um SO do zero.

- **Mapa completo do projeto**: novo capítulo 09 do manual
  (`docs/manual/09-mapa-do-projeto.md`) explicando para que serve cada
  pasta e o que é cada arquivo, sem exceção — tipo, tamanho, quem usa
  ou gera e se pode editar à mão ou é gerado por script — com árvore
  completa e conferência de cobertura contra `git ls-files`. Cada pasta
  principal ganhou um `README.md` próprio explicando a pasta e listando
  seus arquivos, apontando para o mapa. Sem mudança de comportamento.

- **Documentação completa**: manual em `docs/manual/` (visão geral,
  como usar, como compilar do zero, como criar a ISO e testar,
  arquitetura a fundo, guia do código-fonte, glossário e problemas
  comuns e limitações/escopo/requisitos), galeria de telas reais em
  `docs/telas/` com legendas e README com todas as telas do
  sistema, login/senha de demonstração, limitações, o que ele faz
  e não faz e os requisitos RF/RNF/inversos. Código-fonte e scripts com
  comentários didáticos reforçados passo a passo — o que cada
  comando faz, para que serve cada conjunto de comandos e por que
  nesta ordem — para qualquer pessoa leiga compreender como o
  sistema funciona a fundo. Sem mudança de comportamento.

## [0.3.0] - 2026-12-24

### Adicionado

- **Ambiente gráfico**: após a abertura animada, fade para a tela de
  login idêntica ao Windows no layout (arte própria, avatar com a logo
  real, senha de demonstração pública `4uos` — hash fica para a
  v0.5.0), área de trabalho estilo KDE com barra de tarefas e menu do
  lançador, janela do programa relógio (analógico + digital + data por
  extenso, arrastável, minimizar/maximizar/fechar), mouse PS/2 com
  cursor e clique, RTC lido direto do hardware e Shell de texto com
  Ctrl+Alt+F2/F1 só com login (RF-11).
- Motor de desenho do kernel com quadro reserva (sem piscar), formas
  arredondadas com borda suave, sombras, fontes proporcionais
  pré-renderizadas e papel de parede roxo com ondas; drivers e shell
  organizados em módulos (`kernel/src/drivers/`, `kernel/src/shell/`).

## [0.2.0] - 2026-12-24

### Adicionado

- **Kernel assume**: o bootloader carrega o kernel (`EFI/BOOT/KERNEL.ELF`)
  da partição EFI, entrega o `BootInfo` (crate `comum`: framebuffer
  aceso, estado da animação, mapa de memória, hora do RTC), sai dos
  boot services e salta para o kernel Rust `no_std`
  (`x86_64-unknown-none`), que continua a animação do frame seguinte,
  sem piscar, igual ao Windows.
- Modo detalhado **do kernel** com Esc: mensagens próprias com dados
  reais (resolução, frame da entrega, regiões e MiB de memória, hora
  do RTC), teclado PS/2 e tempo pelo TSC, sem firmware.
- Fonte suave do kernel (atlas de glifos pré-renderizado) para escrever
  mensagens com números reais; log de diagnóstico do boot na serial.

### Alterado

- Imagem FAT de 6 MiB para 12 MiB (bootloader + kernel, cada um com os
  assets da animação); ISO de ~12,4 MiB, só na release, sem compactar.

## [0.1.2] - 2026-12-23

### Adicionado

- Modo detalhado com **Esc**: durante a abertura, Esc alterna para as
  mensagens reais do boot e Esc de novo volta à tela animada. O
  bootloader lê o teclado pelo Simple Text Input do UEFI, sem parar a
  animação. Dica no rodapé vira "Pressione Esc para ver os detalhes".

### Alterado

- Ctrl+Alt+Del descartado como tecla do modo detalhado (decisão do
  criador: reinicia a máquina ou entra na BIOS); D-01 encerrada.
- ISO enxuta: imagem FAT de 6 MiB (FAT16) e sem cópia duplicada do
  bootloader dentro da ISO; a ISO caiu de ~68 MiB para ~6,4 MiB,
  publicada só como asset da release, sem compactar.

## [0.1.1] - 2026-12-23

### Adicionado

- Tela de abertura idêntica ao conceito aprovado: animação real da logo
  (60 frames do raio) em loop no bootloader, no ritmo original, com
  arte real embutida e fonte suave — sem desenho quadrado por código e
  sem círculo girando. Interface `BootInfo`/`EstadoAnimacao` definida
  para o kernel continuar a mesma animação sem piscar na v0.2.0, igual
  ao Windows. Código-fonte documentado didaticamente em português.

## [0.1.0] - 2026-12-23

### Adicionado

- Entrega **v0.1.0 — Acorda**: bootloader UEFI mínimo em Rust `no_std`, sem dependências,
  que obtém o framebuffer GOP, desenha a tela inicial do 4UOS por software
  e para com segurança. Scripts `scripts/build-image.sh` (gera a imagem
  FAT/EFI bootável) e `scripts/run-qemu.sh` (testa no QEMU+OVMF e captura
  a tela). Documentação didática em `docs/entregas/v0.1.0/acorda.md`.
- Estrutura local do projeto: `bootloader/`, `kernel/`, `drivers/`,
  `shell/`, `userland/`, `assets/`, `tests/` e `scripts/`.
- Toolchain Rust fixada em `rust-toolchain.toml`.
