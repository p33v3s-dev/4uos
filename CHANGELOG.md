# Changelog

Todas as mudanças relevantes do 4UOS são registradas aqui, no formato
[Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/), e o projeto
segue [Versionamento Semântico](https://semver.org/lang/pt-BR/).

## [Não lançado]

### Alterado

- ISO enxuta: imagem FAT de 6 MiB (FAT16) e sem cópia duplicada do
  bootloader dentro da ISO; a ISO da v0.1.1 caiu de ~68 MiB para
  ~6,4 MiB, publicada só como asset da release, sem compactar.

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
