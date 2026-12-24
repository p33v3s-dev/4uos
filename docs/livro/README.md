# Bíblia do 4UOS

Livro educacional original do projeto, em DOCX: como um sistema operacional
funciona e como construir o seu do zero, seguindo o 4UOS passo a passo.

- `biblia-do-4uos.docx` — o livro pronto para ler (52 páginas).
- `conteudo.py` — o texto integral, organizado em partes e capítulos.
- `gerar-biblia.py` — o gerador: desenha os diagramas originais e monta o DOCX.
- `figuras/` — diagramas gerados pelo script.
- `prova/` — PDF e amostras de páginas para conferência visual.

Para regenerar: `python3 docs/livro/gerar-biblia.py`
(requer `python-docx` e `Pillow`).

Texto, diagramas e exemplos são originais deste projeto; as capturas são do
próprio 4UOS. Nomes de terceiros aparecem só de forma nominativa.
