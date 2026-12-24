# `bootloader/` — O bootloader UEFI

O primeiro código nosso que roda ao ligar: acende a abertura animada, carrega o kernel e entrega o controle. Entra a crate do bootloader e seus assets embutidos. Não entra lógica do sistema depois do boot — isso é do kernel.

## Arquivos desta pasta

- [`Cargo.lock`](Cargo.lock) — Trava de versões das dependências do bootloader, gerada pelo Cargo: registra exatamente quais versões foram resolvidas (só `comum`, local), para compilar igual em qualquer máquina. *(tipo: configuração)*
- [`Cargo.toml`](Cargo.toml) — A “ficha” da crate do bootloader para o Cargo: nome, versão, edição do Rust, licença, perfil de release (`panic = abort`, otimização por tamanho) e a única dependência, a crate `comum`. *(tipo: configuração)*
- [`README.md`](README.md) — Explica a pasta `bootloader/` (o bootloader uefi) e lista seus arquivos, apontando para o mapa completo do projeto. *(tipo: documento)*

## Subpastas

- [`assets/`](assets/) — Assets embutidos no bootloader: Pixels crus gerados por script a partir da arte real e das fontes, colados no binário com `include_bytes!`.
- [`src/`](src/) — Código-fonte do bootloader: Um arquivo só, comentado passo a passo.

Mapa completo, com cada pasta e cada arquivo do projeto: [docs/manual/09-mapa-do-projeto.md](../docs/manual/09-mapa-do-projeto.md).
