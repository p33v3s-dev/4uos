# `bootloader/assets/` — Assets embutidos no bootloader

Pixels crus gerados por script a partir da arte real e das fontes, colados no binário com `include_bytes!`. Entra só asset gerado + a etiqueta de dimensões. Não se edita à mão: muda-se a arte/script e regenera.

## Arquivos desta pasta

- [`README.md`](README.md) — Explica a pasta `bootloader/assets/` (assets embutidos no bootloader) e lista seus arquivos, apontando para o mapa completo do projeto. *(tipo: documento)*
- [`animacao.bin`](animacao.bin) — A animação real da logo (60 frames, 480×480) em formato compacto próprio: paleta de 256 cores + diferença (delta XOR) entre frames + compressão RLE simples. *(tipo: asset gerado)*
- [`assets.rs`](assets.rs) — A “etiqueta” dos assets do bootloader: largura/altura de cada texto, tamanho e durações dos 60 frames da animação. *(tipo: asset gerado)*
- [`detalhe-1.alpha`](detalhe-1.alpha) — Máscara alpha (541×34) da linha 1 do modo detalhado do bootloader (Esc na abertura): “[ OK ] Firmware UEFI carregou o bootloader”. *(tipo: asset gerado)*
- [`detalhe-2.alpha`](detalhe-2.alpha) — Máscara alpha (545×35) da linha 2 do modo detalhado do bootloader (Esc na abertura): “[ OK ] Tela GOP aberta e framebuffer pronto”. *(tipo: asset gerado)*
- [`detalhe-3.alpha`](detalhe-3.alpha) — Máscara alpha (605×35) da linha 3 do modo detalhado do bootloader (Esc na abertura): “[ OK ] Memória do boot preparada pelo firmware”. *(tipo: asset gerado)*
- [`detalhe-4.alpha`](detalhe-4.alpha) — Máscara alpha (567×35) da linha 4 do modo detalhado do bootloader (Esc na abertura): “[ OK ] Animação da logo carregada: 60 frames”. *(tipo: asset gerado)*
- [`detalhe-5.alpha`](detalhe-5.alpha) — Máscara alpha (606×34) da linha 5 do modo detalhado do bootloader (Esc na abertura): “[ OK ] Teclado lido pelo Simple Text Input do UEFI”. *(tipo: asset gerado)*
- [`detalhe-6.alpha`](detalhe-6.alpha) — Máscara alpha (758×34) da linha 6 do modo detalhado do bootloader (Esc na abertura): “[ OK ] Kernel carregado da partição EFI e pronto para assumir”. *(tipo: asset gerado)*
- [`detalhe-7.alpha`](detalhe-7.alpha) — Máscara alpha (446×35) da linha 7 do modo detalhado do bootloader (Esc na abertura): “Pressione Esc para voltar à abertura”. *(tipo: asset gerado)*
- [`detalhe-titulo.alpha`](detalhe-titulo.alpha) — Máscara alpha (475×39) do título do modo detalhado do bootloader: “4UOS · modo detalhado”. *(tipo: asset gerado)*
- [`dica.alpha`](dica.alpha) — Máscara alpha (394×31) da dica do rodapé da abertura: “Pressione Esc para ver os detalhes”. *(tipo: asset gerado)*
- [`logo.rgb`](logo.rgb) — A logo estática em pixels crus RGB888 (640×640, 3 bytes por pixel, sem cabeçalho), derivada da arte oficial reenquadrada com a cauda orbital inteira. *(tipo: asset gerado)*
- [`subtitulo.alpha`](subtitulo.alpha) — Máscara alpha (306×34) do subtítulo “Iniciando o sistema”, em Noto Sans Light, exibido sob o nome na abertura. *(tipo: asset gerado)*
- [`titulo.alpha`](titulo.alpha) — Máscara de transparência (1 byte por pixel, 254×74) do texto “4UOS” da abertura, renderizada da fonte Noto Sans Bold com suavização. *(tipo: asset gerado)*

Mapa completo, com cada pasta e cada arquivo do projeto: [docs/manual/09-mapa-do-projeto.md](../../docs/manual/09-mapa-do-projeto.md).
