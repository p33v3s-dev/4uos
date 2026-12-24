# `kernel/` — O kernel

O coração do sistema: assume a máquina sem firmware, continua a animação, mostra login, área de trabalho e Shell. Entra a crate do kernel, seu script de ligação, assets e módulos. Não entra programa de usuário separado (futuro `userland/`).

## Arquivos desta pasta

- [`Cargo.lock`](Cargo.lock) — Trava de versões das dependências do kernel, gerada pelo Cargo (só `comum`, local). *(tipo: configuração)*
- [`Cargo.toml`](Cargo.toml) — Ficha da crate do kernel: nome, versão (acompanha a release), perfil de release e a única dependência, a crate `comum`. *(tipo: configuração)*
- [`README.md`](README.md) — Explica a pasta `kernel/` (o kernel) e lista seus arquivos, apontando para o mapa completo do projeto. *(tipo: documento)*
- [`linker.ld`](linker.ld) — Script de ligação do kernel: diz ao linker onde cada pedaço mora na memória física (a partir de 64 MiB, cada seção numa página nova) e que a primeira instrução é o `_start`. *(tipo: configuração)*

## Subpastas

- [`.cargo/`](.cargo/) — Configuração de compilação do kernel: Configuração que o Cargo lê ao compilar de dentro de `kernel/`: script de ligação próprio e endereços fixos.
- [`assets/`](assets/) — Assets embutidos no kernel: Fontes pré-renderizadas, avatar do login e cursor do mouse, gerados por script e embutidos no binário.
- [`src/`](src/) — Código-fonte do kernel: O maestro (`main.rs`), a animação continuada, o tempo (TSC) e as subpastas de drivers e interface.

Mapa completo, com cada pasta e cada arquivo do projeto: [docs/manual/09-mapa-do-projeto.md](../docs/manual/09-mapa-do-projeto.md).
