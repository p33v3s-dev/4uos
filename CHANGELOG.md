# Changelog

Todas as mudanças relevantes do 4UOS são registradas aqui, no formato
[Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/), e o projeto
segue [Versionamento Semântico](https://semver.org/lang/pt-BR/).

## [Não lançado]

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
