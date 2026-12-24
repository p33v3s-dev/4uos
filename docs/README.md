# `docs/` — Toda a documentação

Manual, etapas da metodologia, entregas com provas, galeria de telas, conceito aprovado e guia de teste. Entra documento e captura de prova. Não entra código nem artefato de compilação.

## Arquivos desta pasta

- [`README.md`](README.md) — Explica a pasta `docs/` (toda a documentação) e lista seus arquivos, apontando para o mapa completo do projeto. *(tipo: documento)*
- [`como-testar.md`](como-testar.md) — Guia curto para testar em casa: baixar a ISO da release, conferir o SHA256, criar a máquina virtual UEFI (VirtualBox, VMware ou QEMU) com Secure Boot desligado e o que esperar ao ligar. *(tipo: documento)*

## Subpastas

- [`conceito/`](conceito/) — Conceito visual aprovado: A imagem de como o sistema deve ficar, aprovada pelo criador, que serve de referência para o visual real.
- [`entregas/`](entregas/) — Relato e prova de cada versão: Uma subpasta por versão entregue, com o relato do que foi feito e as capturas reais de prova no QEMU.
- [`etapas/`](etapas/) — As etapas da metodologia: Os documentos das etapas 1 a 7 (ideia, pesquisa, requisitos, projetos conceitual/lógico/físico e planejamento), aprovados pelo criador.
- [`manual/`](manual/) — O manual completo: A documentação para qualquer pessoa compreender o sistema a fundo: uso, compilação, ISO, arquitetura, código, glossário, problemas, limitações e este mapa.
- [`telas/`](telas/) — Galeria de telas reais: As capturas do sistema rodando, numeradas na ordem do uso e com legendas, para mostrar como o 4UOS é sem precisar ligar nada.

Mapa completo, com cada pasta e cada arquivo do projeto: [docs/manual/09-mapa-do-projeto.md](../docs/manual/09-mapa-do-projeto.md).
