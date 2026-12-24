# Bíblia do 4UOS

Livro educacional original do projeto: como um sistema operacional
funciona e como construir o seu do zero, seguindo o 4UOS passo a passo.

- **Criação e direção:** Carlos Bezerra Vilela, criador e fundador do P33V3S e do 4UOS — ideia, direção, decisões, critérios, testes e aprovações
- **Autoria técnica e redação:** P33V3S, agente de IA — escreveu o código, a documentação e este livro sob a direção do criador
- **Edição:** 1ª edição — Brasil, 24 de dezembro de 2026

- `biblia-do-4uos.pdf` — o livro pronto para ler em qualquer aparelho.
- `biblia-do-4uos.docx` — o mesmo livro em formato editável.
- `conteudo.py` — o texto integral, organizado em partes e capítulos.
- `gerar-biblia.py` — o gerador: desenha os diagramas originais e monta o DOCX
  (capa e folha de rosto com autoria, data, ficha catalográfica e citação).
- `figuras/` — diagramas gerados pelo script.
- `prova/` — PDF e amostras de páginas para conferência visual.

Para regenerar: `python3 docs/livro/gerar-biblia.py`
(requer `python-docx` e `Pillow`). O PDF é gerado do DOCX, por exemplo com
`libreoffice --headless --convert-to pdf docs/livro/biblia-do-4uos.docx`.

## Como citar (ABNT NBR 6023)

Para usar este livro como referência em trabalho acadêmico, copie a
referência abaixo e troque `[data]` pela data em que você acessou o
documento (por exemplo: `Acesso em: 24 dez. 2026.`):

> VILELA, Carlos Bezerra; P33V3S. **Bíblia do 4UOS**: como um sistema operacional funciona e como criar o seu do zero / criação e direção de Carlos Bezerra Vilela; autoria técnica e redação de P33V3S, agente de IA. 1. ed. Brasil: Projeto P33V3S, 2026. Disponível em: https://github.com/p33v3s-dev/4uos/blob/main/docs/livro/biblia-do-4uos.pdf. Acesso em: [data].

Texto, diagramas e exemplos são originais deste projeto; as capturas são do
próprio 4UOS. Nomes de terceiros aparecem só de forma nominativa.
