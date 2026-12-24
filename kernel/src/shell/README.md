# `kernel/src/shell/` — Interface gráfica e console

Login, área de trabalho com janelas/barra e o Shell de texto. Entra o estado e o desenho das telas, usando os drivers. Não entra acesso direto a hardware nem programa separado.

## Arquivos desta pasta

- [`README.md`](README.md) — Explica a pasta `kernel/src/shell/` (interface gráfica e console) e lista seus arquivos, apontando para o mapa completo do projeto. *(tipo: documento)*
- [`console.rs`](console.rs) — O Shell de texto do Ctrl+Alt+F2: inicialmente só com login (usuário e senha), conforme o RF-11; Ctrl+Alt+F1 volta à tela gráfica preservando sessão e janelas. *(tipo: código)*
- [`desktop.rs`](desktop.rs) — A área de trabalho estilo KDE e o programa relógio em janela: papel de parede, barra de tarefas translúcida, menu do lançador, janela arrastável com minimizar/maximizar/fechar e relógio analógico + digital + data por extenso. *(tipo: código)*
- [`login.rs`](login.rs) — A tela de login: fundo roxo desfocado, avatar circular com a logo real, nome do usuário, campo de senha com seta, links e ícones — layout idêntico ao Windows, arte própria. *(tipo: código)*
- [`mod.rs`](mod.rs) — Índice da interface gráfica (o “shell” do projeto lógico): reúne login, área de trabalho e console de texto, e guarda o estado compartilhado das telas. *(tipo: código)*

Mapa completo, com cada pasta e cada arquivo do projeto: [docs/manual/09-mapa-do-projeto.md](../../../docs/manual/09-mapa-do-projeto.md).
