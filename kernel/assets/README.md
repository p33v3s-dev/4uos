# `kernel/assets/` — Assets embutidos no kernel

Fontes pré-renderizadas, avatar do login e cursor do mouse, gerados por script e embutidos no binário. Não se edita à mão: regenera-se com `scripts/gerar-assets.py`.

## Arquivos desta pasta

- [`README.md`](README.md) — Explica a pasta `kernel/assets/` (assets embutidos no kernel) e lista seus arquivos, apontando para o mapa completo do projeto. *(tipo: documento)*
- [`avatar.rgb`](avatar.rgb) — A logo em pixels crus RGB888 (320×320) para o avatar circular da tela de login, derivada da arte oficial com a cauda inteira e respiro. *(tipo: asset gerado)*
- [`cursor-contorno.alpha`](cursor-contorno.alpha) — Máscara alpha (28×40) do contorno da seta do mouse: a borda que separa a seta do fundo. *(tipo: asset gerado)*
- [`cursor-preenchimento.alpha`](cursor-preenchimento.alpha) — Máscara alpha (28×40) do preenchimento da seta do mouse: onde a seta é “tinta”. *(tipo: asset gerado)*
- [`fonte-grande.alpha`](fonte-grande.alpha) — Atlas da fonte proporcional “grande” (linha de 89 px): máscara alpha de cada um dos 126 caracteres, para números grandes do relógio digital. *(tipo: asset gerado)*
- [`fonte-leve.alpha`](fonte-leve.alpha) — Atlas da fonte proporcional “leve” (linha de 30 px): máscara alpha de cada um dos 126 caracteres, para texto comum em peso leve (Light). *(tipo: asset gerado)*
- [`fonte-media.alpha`](fonte-media.alpha) — Atlas da fonte proporcional “media” (linha de 36 px): máscara alpha de cada um dos 126 caracteres, para textos de destaque médio. *(tipo: asset gerado)*
- [`fonte-negrito.alpha`](fonte-negrito.alpha) — Atlas da fonte proporcional “negrito” (linha de 33 px): máscara alpha de cada um dos 126 caracteres, para textos em negrito, como títulos de janela. *(tipo: asset gerado)*
- [`fonte-normal.alpha`](fonte-normal.alpha) — Atlas da fonte proporcional “normal” (linha de 30 px): máscara alpha de cada um dos 126 caracteres, para texto comum da interface. *(tipo: asset gerado)*
- [`fonte-pequena.alpha`](fonte-pequena.alpha) — Atlas da fonte proporcional “pequena” (linha de 25 px): máscara alpha de cada um dos 126 caracteres, para textos miúdos, como a data da barra de tarefas. *(tipo: asset gerado)*
- [`fonte-titulo.alpha`](fonte-titulo.alpha) — Atlas da fonte proporcional “titulo” (linha de 56 px): máscara alpha de cada um dos 126 caracteres, para títulos grandes, como o nome do usuário no login. *(tipo: asset gerado)*
- [`fonte.alpha`](fonte.alpha) — Atlas de glifos de célula fixa (14×26 por caractere, 126 caracteres): uma máscara alpha por caractere, na ordem de `CARACTERES`. *(tipo: asset gerado)*
- [`fonte.rs`](fonte.rs) — A ordem oficial dos 126 caracteres (`CARACTERES`) que todos os atlas de fonte seguem, e o tamanho da célula fixa legada. *(tipo: asset gerado)*
- [`fontes.rs`](fontes.rs) — As medidas das fontes proporcionais do ambiente gráfico: altura da linha e largura de avanço de cada caractere, por tamanho/peso. *(tipo: asset gerado)*

Mapa completo, com cada pasta e cada arquivo do projeto: [docs/manual/09-mapa-do-projeto.md](../../docs/manual/09-mapa-do-projeto.md).
