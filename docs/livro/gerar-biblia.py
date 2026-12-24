#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
Gerador da Bíblia do 4UOS (DOCX).

O que este script faz, passo a passo:
  1. Desenha os diagramas originais do livro com PIL (figuras/).
  2. Monta o documento com python-docx: capa, sumário, partes, capítulos,
     tabelas, figuras com legenda, exercícios e apêndices.
  3. Salva docs/livro/biblia-do-4uos.docx.

O texto vive em conteudo.py (estrutura de dados), separado da montagem,
para qualquer pessoa corrigir um capítulo sem tocar no motor do livro.
Uso:  python3 docs/livro/gerar-biblia.py
"""
import os, textwrap
from PIL import Image, ImageDraw, ImageFont
from docx import Document
from docx.shared import Pt, Cm, RGBColor, Emu
from docx.enum.text import WD_ALIGN_PARAGRAPH, WD_BREAK
from docx.enum.table import WD_TABLE_ALIGNMENT
from docx.enum.section import WD_SECTION
from docx.oxml.ns import qn
from docx.oxml import OxmlElement

BASE = os.path.dirname(os.path.abspath(__file__))
RAIZ = os.path.abspath(os.path.join(BASE, "..", ".."))
FIG = os.path.join(BASE, "figuras")
TELAS = os.path.join(RAIZ, "docs", "telas")
os.makedirs(FIG, exist_ok=True)

ROXO = (124, 58, 237); ROXO_ESC = (46, 16, 101); PRETO = (18, 10, 36)
LILAS = (237, 233, 254); CINZA = (71, 85, 105); BRANCO = (255, 255, 255)
VERDE = (5, 150, 105); AMBAR = (217, 119, 6); AZUL = (37, 99, 235)

def fonte(tam, negrito=False):
    nomes = ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if negrito
             else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]
    for n in nomes:
        if os.path.exists(n):
            return ImageFont.truetype(n, tam)
    return ImageFont.load_default()

def caixa(d, xy, texto, cor=ROXO, cor_texto=BRANCO, tam=30, raio=18, largura_texto=22):
    x0, y0, x1, y1 = xy
    d.rounded_rectangle(xy, radius=raio, fill=cor)
    linhas = []
    for parte in texto.split("\n"):
        linhas += textwrap.wrap(parte, largura_texto) or [""]
    f = fonte(tam, True)
    alt = tam + 8
    y = (y0 + y1) / 2 - alt * len(linhas) / 2
    for ln in linhas:
        w = d.textlength(ln, font=f)
        d.text(((x0 + x1) / 2 - w / 2, y), ln, font=f, fill=cor_texto)
        y += alt

def seta(d, p1, p2, cor=CINZA, largura=6):
    d.line([p1, p2], fill=cor, width=largura)
    import math
    ang = math.atan2(p2[1] - p1[1], p2[0] - p1[0])
    for da in (2.6, -2.6):
        d.line([p2, (p2[0] + 26 * math.cos(ang + da), p2[1] + 26 * math.sin(ang + da))],
               fill=cor, width=largura)

def titulo_fig(d, texto, W):
    f = fonte(38, True)
    d.text((W / 2 - d.textlength(texto, font=f) / 2, 28), texto, font=f, fill=PRETO)

def nova_fig(nome, W=1600, H=950):
    img = Image.new("RGB", (W, H), (250, 249, 255))
    return img, ImageDraw.Draw(img), os.path.join(FIG, nome)

def diag_fluxo_boot():
    img, d, caminho = nova_fig("fig-fluxo-boot.png")
    titulo_fig(d, "O caminho da energia até a área de trabalho", 1600)
    passos = [("Energia\nligada", CINZA), ("Firmware\nUEFI", AZUL), ("Bootloader\n4UOS", ROXO),
              ("Kernel\nassume", ROXO_ESC), ("Login", VERDE), ("Área de\ntrabalho", AMBAR)]
    x = 60
    for i, (t, c) in enumerate(passos):
        caixa(d, (x, 330, x + 215, 560), t, c, tam=32, largura_texto=12)
        if i < len(passos) - 1:
            seta(d, (x + 218, 445), (x + 258, 445))
        x += 255
    d.text((80, 660), "Cada caixa só começa quando a anterior entrega a máquina pronta.", font=fonte(30), fill=CINZA)
    d.text((80, 710), "A animação atravessa a fronteira bootloader → kernel sem piscar.", font=fonte(30), fill=CINZA)
    img.save(caminho); return caminho

def diag_camadas():
    img, d, caminho = nova_fig("fig-camadas.png")
    titulo_fig(d, "As camadas do sistema, de baixo para cima", 1600)
    camadas = [("Pessoa: vê, digita, clica", AMBAR), ("Programas: relógio e futuros aplicativos", VERDE),
               ("Ambiente gráfico: login, janelas, barra de tarefas", ROXO),
               ("Kernel: memória, tempo, entrada, desenho", ROXO_ESC),
               ("Drivers: tela, teclado, mouse, relógio de hardware", AZUL),
               ("Hardware: processador, memória, vídeo, PS/2, RTC", CINZA)]
    y = 130
    for t, c in camadas:
        caixa(d, (220, y, 1380, y + 105), t, c, tam=32, largura_texto=60)
        y += 128
    img.save(caminho); return caminho

def diag_bootinfo():
    img, d, caminho = nova_fig("fig-bootinfo.png")
    titulo_fig(d, "BootInfo: a carta de entrega do bootloader ao kernel", 1600)
    caixa(d, (90, 330, 470, 620), "BOOTLOADER\nprepara tudo", ROXO, tam=34)
    caixa(d, (1130, 330, 1510, 620), "KERNEL\nrecebe e continua", ROXO_ESC, tam=34)
    itens = ["tela acesa (framebuffer)", "estado da animação", "mapa da memória", "hora do RTC"]
    y = 250
    for it in itens:
        caixa(d, (560, y, 1040, y + 95), it, LILAS, PRETO, tam=30, largura_texto=30)
        seta(d, (475, 475), (555, y + 47)); seta(d, (1045, y + 47), (1125, 475))
        y += 125
    img.save(caminho); return caminho

def diag_memoria():
    img, d, caminho = nova_fig("fig-memoria.png")
    titulo_fig(d, "O mapa da memória: nem tudo que existe pode ser usado", 1600)
    regioes = [("Firmware\n(reservado)", CINZA, 300), ("Kernel\n(código e dados)", ROXO_ESC, 340),
               ("Livre\n(para o futuro)", VERDE, 520), ("Dispositivos\n(memória de vídeo)", AMBAR, 280)]
    x = 70
    for t, c, w in regioes:
        caixa(d, (x, 300, x + w, 620), t, c, tam=30, largura_texto=18)
        x += w + 18
    d.text((80, 700), "O firmware entrega o mapa; o kernel só pisa onde o mapa diz “livre”.", font=fonte(30), fill=CINZA)
    img.save(caminho); return caminho

def diag_framebuffer():
    img, d, caminho = nova_fig("fig-framebuffer.png")
    titulo_fig(d, "Framebuffer: a tela é uma grade de números na memória", 1600)
    for lin in range(6):
        for col in range(10):
            cor = (124 - lin * 8, 58 + col * 6, 237 - col * 10)
            d.rounded_rectangle((140 + col * 92, 180 + lin * 92, 218 + col * 92, 258 + lin * 92),
                                radius=10, fill=cor)
    caixa(d, (1120, 300, 1500, 470), "cada quadradinho\n= 1 pixel\n= 4 bytes", LILAS, PRETO, tam=32)
    caixa(d, (1120, 520, 1500, 690), "escrever na memória\n= acender a tela", ROXO, tam=32)
    d.text((140, 790), "Endereço do pixel = base + (linha × largura + coluna) × 4", font=fonte(32, True), fill=PRETO)
    img.save(caminho); return caminho

def diag_ps2():
    img, d, caminho = nova_fig("fig-ps2.png")
    titulo_fig(d, "PS/2: o hardware avisa por bytes, o driver traduz", 1600)
    caixa(d, (80, 300, 420, 560), "TECLADO\napertou “4”", AZUL, tam=32)
    caixa(d, (590, 300, 1010, 560), "controlador PS/2\nportas 0x60 / 0x64", CINZA, tam=32)
    caixa(d, (1180, 300, 1520, 560), "DRIVER\n“tecla 4”", ROXO_ESC, tam=32)
    seta(d, (425, 430), (585, 430)); seta(d, (1015, 430), (1175, 430))
    d.text((590, 620), "byte 0x05 = apertou    byte 0x85 = soltou", font=fonte(30, True), fill=PRETO)
    d.text((80, 730), "O mouse usa o mesmo canal, com pacotes de 3 bytes: botões, X e Y.", font=fonte(30), fill=CINZA)
    img.save(caminho); return caminho

def diag_desenho():
    img, d, caminho = nova_fig("fig-desenho.png")
    titulo_fig(d, "Desenhar sem piscar: o quadro nasce escondido", 1600)
    caixa(d, (80, 320, 460, 600), "1. desenha tudo\nno backbuffer", ROXO, tam=32)
    caixa(d, (610, 320, 990, 600), "2. quadro\ncompleto", VERDE, tam=32)
    caixa(d, (1140, 320, 1520, 600), "3. copia de uma vez\npara a tela", ROXO_ESC, tam=32)
    seta(d, (465, 460), (605, 460)); seta(d, (995, 460), (1135, 460))
    d.text((80, 700), "Quem olha nunca vê o desenho pela metade: por isso não pisca.", font=fonte(30), fill=CINZA)
    img.save(caminho); return caminho

def diag_janelas():
    img, d, caminho = nova_fig("fig-janelas.png")
    titulo_fig(d, "Anatomia de uma janela do 4UOS", 1600)
    d.rounded_rectangle((300, 170, 1300, 780), radius=28, fill=BRANCO, outline=ROXO, width=6)
    d.rounded_rectangle((300, 170, 1300, 280), radius=28, fill=ROXO)
    d.rectangle((300, 240, 1300, 280), fill=ROXO)
    d.text((350, 200), "Relógio", font=fonte(36, True), fill=BRANCO)
    for i, s in enumerate(["—", "▢", "✕"]):
        d.text((1120 + i * 62, 198), s, font=fonte(36, True), fill=BRANCO)
    d.ellipse((620, 360, 980, 720), outline=ROXO_ESC, width=10)
    d.line([(800, 540), (800, 430)], fill=PRETO, width=10)
    d.line([(800, 540), (900, 580)], fill=PRETO, width=8)
    d.text((330, 820), "barra de título arrasta  ·  botões minimizam, maximizam e fecham", font=fonte(30), fill=CINZA)
    img.save(caminho); return caminho

def diag_mapa():
    img, d, caminho = nova_fig("fig-mapa.png")
    titulo_fig(d, "Mapa do projeto: onde mora cada responsabilidade", 1600)
    pastas = [("bootloader/", ROXO), ("comum/", AZUL), ("kernel/", ROXO_ESC), ("scripts/", VERDE),
              ("docs/", AMBAR), ("tests/", CINZA)]
    pos = [(90, 220), (590, 220), (1090, 220), (90, 540), (590, 540), (1090, 540)]
    desc = ["acende a máquina", "contrato BootInfo", "o sistema em si", "compila e gera ISO",
            "manual e telas", "provas e testes"]
    for (nome, cor), (x, y), ds in zip(pastas, pos, desc):
        caixa(d, (x, y, x + 420, y + 150), nome, cor, tam=36)
        d.text((x + 20, y + 165), ds, font=fonte(28), fill=CINZA)
    img.save(caminho); return caminho

def diag_tempo():
    img, d, caminho = nova_fig("fig-tempo.png")
    titulo_fig(d, "Dois relógios: o de parede e o cronômetro", 1600)
    caixa(d, (110, 300, 700, 620), "RTC\n“que horas são?”\ndata e hora reais", AZUL, tam=34)
    caixa(d, (900, 300, 1490, 620), "TSC\n“quanto tempo passou?”\nconta ciclos do processador", ROXO_ESC, tam=34)
    d.text((110, 700), "O relógio da barra usa o RTC; a animação e os prazos usam o TSC.", font=fonte(30), fill=CINZA)
    img.save(caminho); return caminho

DIAGRAMAS = {
    "fluxo-boot": diag_fluxo_boot, "camadas": diag_camadas, "bootinfo": diag_bootinfo,
    "memoria": diag_memoria, "framebuffer": diag_framebuffer, "ps2": diag_ps2,
    "desenho": diag_desenho, "janelas": diag_janelas, "mapa": diag_mapa, "tempo": diag_tempo,
}

# ------------------------- montagem do DOCX -------------------------
from conteudo import PARTES, GLOSSARIO, COMANDOS, REFERENCIAS
import sys
sys.path.insert(0, BASE)

def sombrear(celula, cor_hex):
    tcPr = celula._tc.get_or_add_tcPr()
    shd = OxmlElement("w:shd"); shd.set(qn("w:fill"), cor_hex); tcPr.append(shd)

def campo(paragrafo, instrucao):
    run = paragrafo.add_run()
    for tag, valor in (("begin", None), (None, instrucao), ("end", None)):
        if tag:
            el = OxmlElement("w:fldChar"); el.set(qn("w:fldCharType"), tag)
        else:
            el = OxmlElement("w:instrText"); el.set(qn("xml:space"), "preserve"); el.text = valor
        run._r.append(el)

# Identificação bibliográfica da obra (capa, folha de rosto e citação).
# A autoria aparece no livro por pedido expresso do criador.
AUTORES = "Carlos Bezerra Vilela e P33V3S (agente de IA)"
# Papéis, com sinceridade: nem inflar nem apagar o crédito de ninguém.
PAPEL_CARLOS = "Criação e direção: Carlos Bezerra Vilela, criador e fundador do P33V3S e do 4UOS"
PAPEL_P33V3S = "Autoria técnica e redação: P33V3S, agente de IA"
DATA_CRIACAO = "24 de dezembro de 2026"
EDICAO = "1ª edição"
LOCAL = "Brasil"
URL_LIVRO = "https://github.com/p33v3s-dev/4uos/blob/main/docs/livro/biblia-do-4uos.pdf"
# Referência ABNT NBR 6023 pronta para copiar; quem cita troca [data]
# pela data real do acesso (ex.: Acesso em: 24 dez. 2026.).
CITACAO_ABNT = (
    "VILELA, Carlos Bezerra; P33V3S. Bíblia do 4UOS: como um sistema "
    "operacional funciona e como criar o seu do zero / criação e direção "
    "de Carlos Bezerra Vilela; autoria técnica e redação de P33V3S, "
    "agente de IA. 1. ed. Brasil: "
    f"Projeto P33V3S, 2026. Disponível em: {URL_LIVRO}. Acesso em: [data]."
)

def montar():
    for fn in DIAGRAMAS.values():
        fn()
    doc = Document()
    # Metadados do arquivo: autor e título aparecem nas propriedades do DOCX.
    props = doc.core_properties
    props.title = "Bíblia do 4UOS"
    props.subject = "Como um sistema operacional funciona e como criar o seu do zero"
    props.author = AUTORES
    props.keywords = "4UOS, sistema operacional, bootloader, kernel, drivers, Rust"
    props.comments = f"{EDICAO}, {LOCAL}, {DATA_CRIACAO}."
    sec = doc.sections[0]
    sec.page_width, sec.page_height = Cm(21), Cm(29.7)
    sec.top_margin = sec.bottom_margin = Cm(2.2)
    sec.left_margin = sec.right_margin = Cm(2.4)
    estilos = doc.styles
    normal = estilos["Normal"]; normal.font.name = "Georgia"; normal.font.size = Pt(11.5)
    normal.paragraph_format.space_after = Pt(8); normal.paragraph_format.line_spacing = 1.18
    normal.paragraph_format.alignment = WD_ALIGN_PARAGRAPH.JUSTIFY
    for nome, tam, cor in (("Heading 1", 22, ROXO_ESC), ("Heading 2", 16, ROXO), ("Heading 3", 13, PRETO)):
        e = estilos[nome]; e.font.name = "Calibri"; e.font.size = Pt(tam); e.font.bold = True
        e.font.color.rgb = RGBColor(*cor); e.paragraph_format.space_before = Pt(16)
        e.paragraph_format.space_after = Pt(8); e.paragraph_format.keep_with_next = True
        e.paragraph_format.alignment = WD_ALIGN_PARAGRAPH.LEFT
    # cabeçalho e rodapé com numeração
    cab = sec.header.paragraphs[0]; cab.alignment = WD_ALIGN_PARAGRAPH.CENTER
    r = cab.add_run("BÍBLIA DO 4UOS  ·  como um sistema operacional funciona")
    r.font.size = Pt(8.5); r.font.color.rgb = RGBColor(*CINZA); r.font.name = "Calibri"
    rod = sec.footer.paragraphs[0]; rod.alignment = WD_ALIGN_PARAGRAPH.CENTER
    r = rod.add_run("4UOS — material educacional original  ·  página ")
    r.font.size = Pt(8.5); r.font.color.rgb = RGBColor(*CINZA)
    campo(rod, "PAGE")

    def p(texto, estilo=None, alinhamento=None, tam=None, negrito=False, cor=None):
        par = doc.add_paragraph(style=estilo)
        if alinhamento: par.alignment = alinhamento
        run = par.add_run(texto); run.bold = negrito
        if tam: run.font.size = Pt(tam)
        if cor: run.font.color.rgb = RGBColor(*cor)
        return par

    def figura(caminho, legenda):
        par = doc.add_paragraph(); par.alignment = WD_ALIGN_PARAGRAPH.CENTER
        par.add_run().add_picture(caminho, width=Cm(15.2))
        cap = p(legenda, alinhamento=WD_ALIGN_PARAGRAPH.CENTER, tam=9.5, cor=CINZA)
        cap.paragraph_format.space_after = Pt(14)

    def tabela(linhas):
        tab = doc.add_table(rows=0, cols=len(linhas[0]))
        tab.style = "Table Grid"; tab.alignment = WD_TABLE_ALIGNMENT.CENTER
        for i, linha in enumerate(linhas):
            celulas = tab.add_row().cells
            for j, texto in enumerate(linha):
                celulas[j].text = ""
                run = celulas[j].paragraphs[0].add_run(texto)
                run.font.size = Pt(10); run.font.name = "Calibri"
                if i == 0:
                    run.bold = True; run.font.color.rgb = RGBColor(*BRANCO)
                    sombrear(celulas[j], "2E1065")
                elif i % 2 == 0:
                    sombrear(celulas[j], "EDE9FE")
        doc.add_paragraph().paragraph_format.space_after = Pt(6)

    # ---- capa ----
    p("4UOS", alinhamento=WD_ALIGN_PARAGRAPH.CENTER, tam=44, negrito=True, cor=ROXO_ESC)
    p("for-you-OS · para você", alinhamento=WD_ALIGN_PARAGRAPH.CENTER, tam=16, cor=CINZA)
    p("A BÍBLIA DO 4UOS", alinhamento=WD_ALIGN_PARAGRAPH.CENTER, tam=30, negrito=True, cor=PRETO)
    p("Como um sistema operacional funciona — e como construir o seu, do zero",
      alinhamento=WD_ALIGN_PARAGRAPH.CENTER, tam=15, cor=ROXO)
    tela = os.path.join(TELAS, "05-area-de-trabalho.png")
    if os.path.exists(tela): figura(tela, "A área de trabalho do 4UOS, sistema estudado neste livro.")
    p("Bootloader · Kernel · Drivers · Ambiente gráfico · Compilação · ISO",
      alinhamento=WD_ALIGN_PARAGRAPH.CENTER, tam=12, cor=CINZA)
    p(PAPEL_CARLOS, alinhamento=WD_ALIGN_PARAGRAPH.CENTER, tam=12.5, negrito=True, cor=PRETO)
    p(PAPEL_P33V3S, alinhamento=WD_ALIGN_PARAGRAPH.CENTER, tam=12.5, negrito=True, cor=PRETO)
    p(f"{EDICAO} · {LOCAL} · {DATA_CRIACAO}",
      alinhamento=WD_ALIGN_PARAGRAPH.CENTER, tam=12, cor=CINZA)
    doc.add_page_break()

    # ---- folha de rosto: autoria, ficha e como citar ----
    p(PAPEL_CARLOS, alinhamento=WD_ALIGN_PARAGRAPH.CENTER, tam=13, negrito=True, cor=PRETO)
    p(PAPEL_P33V3S, alinhamento=WD_ALIGN_PARAGRAPH.CENTER, tam=13, negrito=True, cor=PRETO)
    doc.add_paragraph()
    p("A BÍBLIA DO 4UOS", alinhamento=WD_ALIGN_PARAGRAPH.CENTER, tam=26, negrito=True, cor=PRETO)
    p("Como um sistema operacional funciona — e como construir o seu, do zero",
      alinhamento=WD_ALIGN_PARAGRAPH.CENTER, tam=13, cor=ROXO)
    doc.add_paragraph()
    p(f"{EDICAO}", alinhamento=WD_ALIGN_PARAGRAPH.CENTER, tam=12, cor=CINZA)
    p(LOCAL, alinhamento=WD_ALIGN_PARAGRAPH.CENTER, tam=12, cor=CINZA)
    p(DATA_CRIACAO, alinhamento=WD_ALIGN_PARAGRAPH.CENTER, tam=12, cor=CINZA)
    doc.add_paragraph()

    doc.add_heading("Ficha catalográfica", level=2)
    tabela([
        ["Campo", "Descrição"],
        ["Criação e direção", "Carlos Bezerra Vilela — criador e fundador do P33V3S e do 4UOS: ideia, direção, decisões, critérios, testes e aprovações"],
        ["Autoria técnica e redação", "P33V3S, agente de IA — escreveu o código, a documentação e este livro sob a direção do criador"],
        ["Título", "Bíblia do 4UOS: como um sistema operacional funciona e como criar o seu do zero"],
        ["Edição", EDICAO],
        ["Local e data", f"{LOCAL}, {DATA_CRIACAO}"],
        ["Publicação", "Projeto P33V3S — documento eletrônico (PDF e DOCX)"],
        ["Assuntos", "Sistemas operacionais; bootloader; kernel; drivers; ambiente gráfico; Rust"],
        ["Endereço", URL_LIVRO],
    ])

    doc.add_heading("Como citar (ABNT NBR 6023)", level=2)
    p("Para usar este livro como referência em trabalho acadêmico, copie a referência abaixo "
      "e troque [data] pela data em que você acessou o documento (por exemplo: Acesso em: 24 dez. 2026.):")
    # Referência com o título em negrito, como pede a NBR 6023.
    par = doc.add_paragraph()
    par.paragraph_format.left_indent = Cm(0.8)
    par.paragraph_format.right_indent = Cm(0.8)
    for texto, negrito in (
        ("VILELA, Carlos Bezerra; P33V3S. ", False),
        ("Bíblia do 4UOS", True),
        (": como um sistema operacional funciona e como criar o seu do zero / "
         "criação e direção de Carlos Bezerra Vilela; autoria técnica e redação "
         "de P33V3S, agente de IA. "
         f"1. ed. Brasil: Projeto P33V3S, 2026. Disponível em: {URL_LIVRO}. "
         "Acesso em: [data].", False),
    ):
        run = par.add_run(texto); run.bold = negrito; run.font.size = Pt(11)

    # ---- créditos: quem fez o quê, com sinceridade ----
    doc.add_heading("Créditos: quem fez o quê", level=1)
    p("Este livro registra a autoria com honestidade, porque crédito justo também faz parte do aprendizado. "
      "Carlos Bezerra Vilela é o criador e fundador do P33V3S e do 4UOS. A ideia, a direção, as decisões, "
      "os critérios de qualidade, os testes e as aprovações são dele: foi ele quem definiu o que o sistema "
      "deveria ser, corrigiu o rumo quando algo não servia, exigiu a documentação completa e decidiu o que "
      "podia ser publicado. Sem essa direção, não existiria projeto — nem este livro.")
    p("P33V3S, agente de inteligência artificial, escreveu o código do sistema, a documentação e o texto "
      "deste livro, sob a direção do criador. Isso significa, sem rodeios: as linhas de Rust, os comentários, "
      "os diagramas, o manual e os capítulos que você está lendo foram produzidos por uma IA trabalhando como "
      "professora, mentora e co-piloto de conhecimento — e revisados, testados e aprovados pelo criador antes "
      "de cada publicação.")
    p("Nenhum dos dois créditos apaga o outro. Dizer que o criador escreveu o código seria falso; dizer que a "
      "IA criou o projeto sozinha também seria. O 4UOS é, justamente, um estudo de como uma pessoa dirigindo "
      "com critério e uma IA executando com transparência podem construir — e ensinar — um sistema operacional "
      "do zero. Quem citar esta obra deve preservar essa distinção: criação e direção de Carlos Bezerra Vilela; "
      "autoria técnica e redação de P33V3S, agente de IA.")
    tabela([
        ["Quem", "O que fez"],
        ["Carlos Bezerra Vilela (criador e fundador)", "Ideia e propósito; direção do projeto; decisões de nome, visual, licença e tecnologia; critérios de qualidade; testes no painel e na ISO; aprovações de publicação; exigência de documentação completa e desta nota de créditos."],
        ["P33V3S (agente de IA)", "Implementação do bootloader, do kernel, dos drivers e do ambiente gráfico; comentários e documentação; manual, mapa do projeto e este livro, incluindo diagramas e exercícios — sempre sob a direção e a aprovação do criador."],
    ])

    # ---- originalidade ----
    doc.add_heading("Sobre este livro", level=1)
    p("Este livro foi escrito para o projeto 4UOS, um sistema operacional de aprendizagem construído do zero em Rust. "
      "O texto, os diagramas e os exemplos são originais, criados para esta obra em palavras próprias; as capturas de tela "
      "são do próprio sistema. Nomes de tecnologias de terceiros aparecem apenas quando necessário para identificá-las, "
      "sem logotipos, artes ou textos alheios.")
    p("O código do 4UOS é distribuído sob a licença BSD de duas cláusulas, que permite estudar, copiar e modificar "
      "mantendo o aviso de copyright e a licença. Este livro acompanha esse espírito: aprenda, replique, melhore — "
      "e credite a origem. Nenhuma obra pode prometer, com honestidade, ausência absoluta de risco jurídico em todos "
      "os lugares do mundo; o que se afirma aqui é o compromisso verificável de originalidade: nada foi copiado, "
      "tudo foi escrito e desenhado para este projeto.")
    p("Como ler: cada parte constrói sobre a anterior, mas os capítulos também funcionam como consulta. "
      "Ao fim de cada capítulo há exercícios; tente respondê-los sem olhar o texto. Se travar, o modo detalhado "
      "do sistema (tecla Esc durante a abertura) e o manual do projeto são seus companheiros de bancada.")

    # ---- sumário ----
    doc.add_heading("Sumário", level=1)
    par = doc.add_paragraph(); campo(par, 'TOC \\o "1-3" \\h \\z \\u')
    p("(No Word ou LibreOffice, clique com o botão direito neste sumário e escolha atualizar para paginar.)",
      tam=9.5, cor=CINZA)
    numero = 0
    for titulo_parte, _intro, capitulos in PARTES:
        p(titulo_parte, tam=12.5, negrito=True, cor=ROXO_ESC)
        for titulo_cap, *_ in capitulos:
            numero += 1
            p(f"    Capítulo {numero} — {titulo_cap}", tam=11.5)
    p("Apêndices — glossário, comandos do projeto e referências", tam=12.5, negrito=True, cor=ROXO_ESC)
    doc.add_page_break()

    # ---- prefácio ----
    doc.add_heading("Prefácio: um sistema pequeno para entender os grandes", level=1)
    p("Todo computador moderno esconde uma cidade inteira atrás de uma tela bonita. Este livro abre as portas dessa "
      "cidade usando um sistema pequeno o bastante para ser conhecido rua por rua: o 4UOS. Ele acende com uma "
      "animação, pede uma senha, abre uma área de trabalho com relógio em janela e ainda guarda um console de texto "
      "atrás de uma combinação de teclas. Pouco, perto dos gigantes — e exatamente por isso, ensinável por inteiro.")
    p("A promessa é simples e exigente: ao fechar o livro, você saberá explicar o que acontece entre apertar o botão "
      "e ver a área de trabalho, conhecerá cada conversa entre hardware, firmware, bootloader, kernel e drivers, e "
      "terá o roteiro para replicar o projeto e começar o seu. Sem palavras difíceis desnecessárias, sem esconder a "
      "complexidade onde ela é real.")
    p("Conhecimento em ação. Otimização com propósito. Tecnologia para evoluir. Boa leitura — e boa construção.")

    # ---- partes e capítulos ----
    numero = 0
    for titulo_parte, intro, capitulos in PARTES:
        doc.add_page_break()
        p(titulo_parte, tam=26, negrito=True, cor=ROXO_ESC)
        p(intro, tam=13, cor=CINZA)
        for titulo_cap, abertura, secoes, exercicios in capitulos:
            numero += 1
            doc.add_heading(f"Capítulo {numero} — {titulo_cap}", level=1)
            p(abertura, tam=12, cor=ROXO)
            for titulo_sec, blocos in secoes:
                doc.add_heading(titulo_sec, level=2)
                for bloco in blocos:
                    tipo = bloco[0]
                    if tipo == "p":
                        p(bloco[1])
                    elif tipo == "lista":
                        for item in bloco[1]:
                            doc.add_paragraph(item, style="List Bullet")
                    elif tipo == "tabela":
                        tabela(bloco[1])
                    elif tipo == "codigo":
                        for linha in bloco[1].split("\n"):
                            par = doc.add_paragraph()
                            par.paragraph_format.left_indent = Cm(1.2)
                            par.paragraph_format.space_after = Pt(2)
                            run = par.add_run(linha); run.font.name = "Consolas"; run.font.size = Pt(10.5)
                            run.font.color.rgb = RGBColor(*ROXO_ESC)
                        doc.add_paragraph().paragraph_format.space_after = Pt(6)
                    elif tipo == "figura":
                        figura(os.path.join(FIG, f"fig-{bloco[1]}.png"), bloco[2])
                    elif tipo == "tela":
                        caminho = os.path.join(TELAS, bloco[1])
                        if os.path.exists(caminho):
                            figura(caminho, bloco[2])
                    elif tipo == "nota":
                        par = doc.add_paragraph()
                        par.paragraph_format.left_indent = Cm(0.8)
                        run = par.add_run("Nota de bancada — " + bloco[1])
                        run.italic = True; run.font.size = Pt(10.5); run.font.color.rgb = RGBColor(*ROXO_ESC)
            doc.add_heading("Exercícios de aprendizagem", level=3)
            for i, ex in enumerate(exercicios, 1):
                par = doc.add_paragraph(f"{i}. {ex}"); par.paragraph_format.left_indent = Cm(0.8)
            p("Orientação de gabarito: respostas boas citam uma tela, um arquivo ou um fato do modo detalhado. "
              "Se a sua resposta não aponta para nada concreto do sistema, volte uma seção e procure o endereço dela.",
              tam=10, cor=CINZA)

    # ---- apêndices ----
    doc.add_page_break()
    p("Apêndices", tam=26, negrito=True, cor=ROXO_ESC)
    doc.add_heading("Apêndice A — Glossário essencial", level=1)
    tabela([["Termo", "Significado em palavras simples"]] + [[a, b] for a, b in GLOSSARIO])
    doc.add_heading("Apêndice B — Comandos e caminhos do projeto", level=1)
    tabela(COMANDOS)
    p("Os comandos completos, com cada opção explicada, vivem nos capítulos 02 e 03 do manual do projeto. "
      "Este apêndice é o mapa rápido para encontrá-los.")
    doc.add_heading("Apêndice C — Requisitos em resumo", level=1)
    tabela([["Família", "Resumo"],
            ["Funcionais (RF-01 a RF-11)", "boot UEFI, abertura animada, Esc detalhado, login, desktop, relógio, entrada PS/2, shell alternável"],
            ["Não funcionais (RNF-01 a RNF-06)", "Rust no_std, unsafe mínimo, senha sem texto puro no desenho futuro, documentação didática, entregas verificáveis, visual familiar com identidade própria"],
            ["Inversos", "não vender produto, não rodar programas alheios, não ser o sistema desktop futuro, máquina virtual primeiro"]])
    doc.add_heading("Apêndice D — Referências e fontes", level=1)
    for ref in REFERENCIAS:
        doc.add_paragraph(ref, style="List Bullet")
    p("Fim. Agora feche o livro, ligue a máquina virtual e aperte Esc durante a abertura: "
      "cada linha do modo detalhado é um capítulo que você já sabe ler.", tam=12.5, cor=ROXO_ESC)

    saida = os.path.join(BASE, "biblia-do-4uos.docx")
    doc.save(saida)
    return saida

if __name__ == "__main__":
    caminho = montar()
    print("gerado:", caminho, os.path.getsize(caminho), "bytes")
