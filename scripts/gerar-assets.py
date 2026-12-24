#!/usr/bin/env python3
"""Gera os assets visuais embutidos no bootloader do 4UOS.

Por que pré-processar? O bootloader roda em Rust `no_std`, sem sistema
operacional por baixo: decodificar PNG e fonte TTF lá dentro seria código
pesado e cheio de `unsafe`. Aqui, no computador de desenvolvimento, a gente
converte a arte real e os textos para pixels crus simples, e o bootloader
só copia esses pixels para a tela com mistura suave (blending).

Entradas:
  - Logo real do P33V3S. Padrão: a versão reenquadrada da logo oficial
    (cauda orbital inteira, fundo preto limpo), derivada de
    ~/workspace/user/files/p33v3s-logo-v2.png. Aceita outro caminho como
    argumento.
  - Fonte Noto Sans do sistema (Bold para o nome, Light para o subtítulo).

Saídas em bootloader/assets/:
  - logo.rgb      pixels RGB888 da logo (fundo preto, como no conceito)
  - titulo.alpha  máscara de transparência (1 byte/pixel) de "4UOS"
  - subtitulo.alpha  idem, "Iniciando o sistema"
  - dica.alpha    idem, "Pressione Esc para ver os detalhes"
  - detalhe-*.alpha  linhas do modo detalhado (Esc), uma por arquivo
  - animacao.bin  frames da animação real do raio, em formato compacto
                  próprio (paleta + delta + RLE, explicado abaixo)
  - assets.rs     dimensões/durações de cada asset, incluído pelo Rust

Uso: scripts/gerar-assets.py [caminho-da-logo.png] [caminho-da-animacao.gif]
Requer: Python 3 + Pillow.
"""
import pathlib
import re
import struct
import sys

from PIL import Image, ImageDraw, ImageFont

RAIZ = pathlib.Path(__file__).resolve().parent.parent
SAIDA = RAIZ / "bootloader" / "assets"
LOGO_PADRAO = (
    pathlib.Path.home()
    / "workspace/p33v3s-avatar-assets/fixed3/p33v3s-logo.png"
)
FONTE_BOLD = "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf"
FONTE_LIGHT = "/usr/share/fonts/truetype/noto/NotoSans-Light.ttf"
FONTE_REGULAR = "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf"

# Tamanho-alvo da logo embutida: grande e nítida na tela de 1280x800 do
# QEMU, sem inchar o binário (640x640x3 = ~1,2 MiB crus).
LOGO_TAMANHO = 640

# Animação oficial real do raio (1728x1728, 60 frames, ciclo de 5 s):
# a luz passa contínua por todo o rabo, incluindo a ponta reconstruída.
ANIMACAO_PADRAO = (
    pathlib.Path.home()
    / "workspace/p33v3s-avatar-assets/nova-animacao"
    / "p33v3s-animacao-trabalhando-original-grande-v8.gif"
)
# 480x480: maior que o tamanho exibido no QEMU (~440 px), então o
# bootloader reduz com bilinear e fica suave; e o arquivo cabe folgado.
ANIMACAO_TAMANHO = 480


def gerar_logo(caminho: pathlib.Path) -> tuple[int, int]:
    """Recorta a logo no conteúdo, redimensiona com Lanczos e salva RGB cru."""
    imagem = Image.open(caminho).convert("RGB")
    # Recorta o preto vazio das bordas: acha a caixa do que não é preto.
    cinza = imagem.convert("L").point(lambda v: 255 if v > 12 else 0)
    caixa = cinza.getbbox()
    if caixa:
        margem = 24
        caixa = (
            max(0, caixa[0] - margem),
            max(0, caixa[1] - margem),
            min(imagem.width, caixa[2] + margem),
            min(imagem.height, caixa[3] + margem),
        )
        imagem = imagem.crop(caixa)
    # Enquadra num quadrado preto para a cauda nunca ser cortada.
    lado = max(imagem.size)
    quadrado = Image.new("RGB", (lado, lado), (0, 0, 0))
    quadrado.paste(imagem, ((lado - imagem.width) // 2, (lado - imagem.height) // 2))
    quadrado = quadrado.resize((LOGO_TAMANHO, LOGO_TAMANHO), Image.LANCZOS)
    (SAIDA / "logo.rgb").write_bytes(quadrado.tobytes())
    return quadrado.size


def gerar_texto(nome: str, texto: str, fonte: str, tamanho: int) -> tuple[int, int]:
    """Renderiza o texto com anti-aliasing e salva só a máscara alpha.

    A cor é escolhida no bootloader; aqui guardamos "quanto de tinta" cada
    pixel tem (0 = transparente, 255 = cheio), o que dá bordas suaves.
    """
    fonte_ttf = ImageFont.truetype(fonte, tamanho)
    # Supersampling 2x: desenha grande e reduz, para borda ainda mais suave.
    escala = 2
    fonte_grande = ImageFont.truetype(fonte, tamanho * escala)
    caixa = ImageDraw.Draw(Image.new("L", (1, 1))).textbbox((0, 0), texto, font=fonte_grande)
    largura = caixa[2] - caixa[0] + 8 * escala
    altura = caixa[3] - caixa[1] + 8 * escala
    mascara = Image.new("L", (largura, altura), 0)
    ImageDraw.Draw(mascara).text(
        (4 * escala - caixa[0], 4 * escala - caixa[1]),
        texto,
        font=fonte_grande,
        fill=255,
    )
    mascara = mascara.resize((largura // escala, altura // escala), Image.LANCZOS)
    (SAIDA / f"{nome}.alpha").write_bytes(mascara.tobytes())
    return mascara.size


def _codificar_delta(delta: bytes) -> bytes:
    """Comprime o delta de um frame com o RLE simples do 4UOS.

    Formato (o decodificador no bootloader tem ~30 linhas):
      - byte 0x00 + contagem u16 (little-endian): repete zero N vezes
        (pixel igual ao frame anterior);
      - byte N de 1..255: seguem N bytes literais de delta.
    Só vale virar "zero run" a partir de 4 zeros; zeros isolados vão
    dentro do literal, porque o token de zero custa 3 bytes.
    """
    saida = bytearray()
    padrao = re.compile(rb"\x00{4,}|(?:[^\x00]|\x00{1,3}(?=[^\x00]))+")
    for trecho in padrao.finditer(delta):
        dados = trecho.group()
        if dados[0] == 0:
            while dados:
                parte, dados = dados[:65535], dados[65535:]
                saida.append(0)
                saida += struct.pack("<H", len(parte))
        else:
            while dados:
                parte, dados = dados[:255], dados[255:]
                saida.append(len(parte))
                saida += parte
    return bytes(saida)


def _decodificar_delta(dados: bytes, tamanho: int) -> bytes:
    """Espelho do decodificador Rust, só para conferir a ida e volta."""
    saida = bytearray()
    i = 0
    while i < len(dados):
        token = dados[i]
        i += 1
        if token == 0:
            contagem = struct.unpack_from("<H", dados, i)[0]
            i += 2
            saida += b"\x00" * contagem
        else:
            saida += dados[i : i + token]
            i += token
    assert len(saida) == tamanho, (len(saida), tamanho)
    return bytes(saida)


def gerar_animacao(caminho: pathlib.Path) -> tuple[int, list[int]]:
    """Converte o GIF oficial em animacao.bin embutível.

    Passo a passo, pensando em qualidade e tamanho:
    1. Lê todos os frames e as durações originais (ritmo preservado).
    2. Acha a caixa de conteúdo de TODOS os frames juntos e recorta uma
       vez só, com margem, enquadrando num quadrado preto — assim a
       cauda/ponta nunca corta e nenhum frame "pula" em relação ao outro.
    3. Reduz cada frame para 480x480 com Lanczos (alta qualidade).
    4. Quantiza para uma paleta compartilhada de 256 cores (a arte é
       roxo sobre preto; 256 cores bastam e cada pixel vira 1 byte).
       Sem dithering, para não criar ruído que pisca entre frames.
    5. Guarda cada frame como DELTA (XOR) contra o anterior: o que não
       mudou vira zero, e zero comprime muito bem com o RLE simples.
       O primeiro frame é delta contra uma tela toda zero (preta).
    6. Confere a ida e volta de cada frame antes de gravar.

    Layout de animacao.bin:
      paleta: 256 cores x 3 bytes (R, G, B)
      por frame: tamanho u32 little-endian + delta comprimido
    """
    gif = Image.open(caminho)
    frames, duracoes = [], []
    for i in range(gif.n_frames):
        gif.seek(i)
        frames.append(gif.convert("RGB").copy())
        duracoes.append(int(gif.info.get("duration") or 80))

    # Caixa de conteúdo unida de todos os frames (limiar: quase-preto).
    caixa = None
    for frame in frames:
        b = frame.convert("L").point(lambda v: 255 if v > 12 else 0).getbbox()
        caixa = b if caixa is None else (
            min(caixa[0], b[0]), min(caixa[1], b[1]),
            max(caixa[2], b[2]), max(caixa[3], b[3]),
        )
    margem = 24
    caixa = (
        max(0, caixa[0] - margem), max(0, caixa[1] - margem),
        min(frames[0].width, caixa[2] + margem),
        min(frames[0].height, caixa[3] + margem),
    )
    lado = max(caixa[2] - caixa[0], caixa[3] - caixa[1])

    reduzidos = []
    for frame in frames:
        recorte = frame.crop(caixa)
        quadrado = Image.new("RGB", (lado, lado), (0, 0, 0))
        quadrado.paste(
            recorte, ((lado - recorte.width) // 2, (lado - recorte.height) // 2)
        )
        reduzidos.append(
            quadrado.resize((ANIMACAO_TAMANHO, ANIMACAO_TAMANHO), Image.LANCZOS)
        )

    # Paleta compartilhada: montagem de frames espalhados pelo ciclo,
    # para a paleta enxergar todas as fases da luz no rabo.
    montagem = Image.new("RGB", (ANIMACAO_TAMANHO * 4, ANIMACAO_TAMANHO * 4))
    for k in range(16):
        montagem.paste(
            reduzidos[min(k * 4, len(reduzidos) - 1)],
            ((k % 4) * ANIMACAO_TAMANHO, (k // 4) * ANIMACAO_TAMANHO),
        )
    paleta_img = montagem.quantize(colors=256, method=Image.MEDIANCUT)
    paleta = bytes(paleta_img.getpalette()[: 256 * 3])

    saida = bytearray(paleta)
    anterior = bytes(ANIMACAO_TAMANHO * ANIMACAO_TAMANHO)
    for frame in reduzidos:
        indices = frame.quantize(palette=paleta_img, dither=Image.NONE).tobytes()
        # XOR rápido via inteiros grandes (evita loop byte a byte).
        delta = (
            int.from_bytes(indices, "little") ^ int.from_bytes(anterior, "little")
        ).to_bytes(len(indices), "little")
        comprimido = _codificar_delta(delta)
        # Conferência: decodificar tem que devolver o frame exato.
        volta = (
            int.from_bytes(_decodificar_delta(comprimido, len(indices)), "little")
            ^ int.from_bytes(anterior, "little")
        ).to_bytes(len(indices), "little")
        assert volta == indices, "ida e volta da animação falhou"
        saida += struct.pack("<I", len(comprimido)) + comprimido
        anterior = indices

    (SAIDA / "animacao.bin").write_bytes(bytes(saida))
    return len(frames), duracoes


# Caracteres que o kernel sabe escrever na tela (modo detalhado).
# A ordem importa: o kernel acha o glifo pelo índice neste texto, que
# também é gerado em kernel/assets/fonte.rs para os dois concordarem.
CARACTERES_KERNEL = (
    " !\"#$%&'()*+,-./0123456789:;<=>?@"
    "ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`"
    "abcdefghijklmnopqrstuvwxyz{|}~"
    "áàâãéêíóôõúçÁÀÂÃÉÊÍÓÔÕÚÇ·—●→←✓°"
)


def gerar_fonte_kernel() -> None:
    """Gera o atlas de glifos do kernel: uma máscara alpha por caractere.

    O kernel escreve mensagens com números reais (memória, hora,
    resolução), então não dá para pré-renderizar a linha inteira como no
    bootloader. Em vez disso, pré-renderizamos cada caractere em fonte
    suave (Noto Sans, anti-aliasing) numa célula fixa, e o kernel só
    carimba os glifos um ao lado do outro — texto de verdade, nada de
    fonte bitmap quadrada desenhada por código.
    """
    saida = RAIZ / "kernel" / "assets"
    saida.mkdir(parents=True, exist_ok=True)
    celula_l, celula_a = 14, 26
    escala = 2
    fonte = ImageFont.truetype(FONTE_REGULAR, 21 * escala)
    atlas = bytearray()
    for caractere in CARACTERES_KERNEL:
        mascara = Image.new("L", (celula_l * escala, celula_a * escala), 0)
        desenho = ImageDraw.Draw(mascara)
        caixa = desenho.textbbox((0, 0), caractere, font=fonte)
        # Centraliza o glifo na célula, na horizontal e na vertical.
        x = (celula_l * escala - (caixa[2] - caixa[0])) // 2 - caixa[0]
        y = (celula_a * escala - (caixa[3] - caixa[1])) // 2 - caixa[1]
        desenho.text((x, y), caractere, font=fonte, fill=255)
        mascara = mascara.resize((celula_l, celula_a), Image.LANCZOS)
        atlas += mascara.tobytes()
    (saida / "fonte.alpha").write_bytes(bytes(atlas))
    caracteres_rust = CARACTERES_KERNEL.replace("\\", "\\\\").replace('"', '\\"')
    (saida / "fonte.rs").write_text(
        "// Gerado por scripts/gerar-assets.py — não editar à mão.\n"
        "// Atlas de glifos do kernel: máscara alpha por caractere,\n"
        "// na ordem de CARACTERES, célula fixa abaixo.\n"
        f"pub const CELULA: (u32, u32) = ({celula_l}, {celula_a});\n"
        f'pub const CARACTERES: &str = "{caracteres_rust}";\n'
    )
    print(f"fonte.alpha: {len(atlas)} bytes ({len(CARACTERES_KERNEL)} glifos)")


# ---------------------------------------------------------------------------
# Ambiente gráfico (v0.3.0): fontes proporcionais, avatar e cursor
# ---------------------------------------------------------------------------
# A fonte de célula fixa do modo detalhado continua existindo, mas login,
# área de trabalho e janela pedem texto proporcional de verdade, em vários
# tamanhos e pesos — como no conceito aprovado. Pré-renderizamos cada
# glifo com anti-aliasing (supersampling 2x) e guardamos a largura de
# avanço de cada caractere; o kernel só carimba as máscaras.

FONTES_GRAFICO = [
    # (nome, arquivo da fonte, tamanho em px)
    ("pequena", FONTE_REGULAR, 15),
    ("normal", FONTE_REGULAR, 19),
    ("leve", FONTE_LIGHT, 19),
    ("media", FONTE_REGULAR, 23),
    ("negrito", FONTE_BOLD, 21),
    ("titulo", FONTE_BOLD, 38),
    ("grande", FONTE_BOLD, 62),
]


def gerar_fontes_grafico() -> None:
    """Gera um atlas proporcional por tamanho/peso em kernel/assets/."""
    saida = RAIZ / "kernel" / "assets"
    saida.mkdir(parents=True, exist_ok=True)
    linhas = [
        "// Gerado por scripts/gerar-assets.py — não editar à mão.",
        "// Fontes proporcionais do ambiente gráfico: uma máscara alpha",
        "// por caractere (ordem de CARACTERES), largura de avanço própria.",
    ]
    for nome, caminho_fonte, tamanho in FONTES_GRAFICO:
        escala = 2
        fonte = ImageFont.truetype(caminho_fonte, tamanho * escala)
        subida, descida = fonte.getmetrics()
        altura = (subida + descida) // escala + 4
        atlas = bytearray()
        larguras = []
        for caractere in CARACTERES_KERNEL:
            avanco = max(1, round(fonte.getlength(caractere) / escala))
            larguras.append(avanco)
            mascara = Image.new("L", (avanco * escala, altura * escala), 0)
            # anchor "la": esquerda + linha do topo das maiúsculas, para
            # todos os glifos compartilharem a mesma linha de base.
            ImageDraw.Draw(mascara).text(
                (0, 2 * escala), caractere, font=fonte, fill=255, anchor="la"
            )
            mascara = mascara.resize((avanco, altura), Image.LANCZOS)
            atlas += mascara.tobytes()
        (saida / f"fonte-{nome}.alpha").write_bytes(bytes(atlas))
        maiusculo = nome.upper()
        linhas.append(f"pub const FONTE_{maiusculo}_ALTURA: u32 = {altura};")
        lista = ", ".join(str(l) for l in larguras)
        linhas.append(
            f"pub const FONTE_{maiusculo}_LARGURAS: [u8; {len(larguras)}] = [{lista}];"
        )
        print(f"fonte-{nome}.alpha: {len(atlas)} bytes, altura {altura}")
    (saida / "fontes.rs").write_text("\n".join(linhas) + "\n")


def gerar_avatar(caminho: pathlib.Path) -> None:
    """Avatar circular do login a partir da arte real da logo.

    Mesmo recorte da logo da abertura (conteúdo inteiro, cauda sem
    corte), 320x320 RGB cru; o kernel recorta o círculo com borda
    suave na hora de desenhar.
    """
    imagem = Image.open(caminho).convert("RGB")
    cinza = imagem.convert("L").point(lambda v: 255 if v > 12 else 0)
    caixa = cinza.getbbox()
    if caixa:
        margem = 24
        caixa = (
            max(0, caixa[0] - margem), max(0, caixa[1] - margem),
            min(imagem.width, caixa[2] + margem),
            min(imagem.height, caixa[3] + margem),
        )
        imagem = imagem.crop(caixa)
    lado = max(imagem.size)
    # Respiro de 12%: a ponta da cauda orbital nunca encosta no recorte
    # circular do login (regra das artes: cauda inteira, sem corte).
    respiro = lado * 12 // 100
    quadrado = Image.new("RGB", (lado + respiro * 2, lado + respiro * 2), (5, 2, 16))
    quadrado.paste(
        imagem,
        (respiro + (lado - imagem.width) // 2, respiro + (lado - imagem.height) // 2),
    )
    quadrado = quadrado.resize((320, 320), Image.LANCZOS)
    saida = RAIZ / "kernel" / "assets"
    (saida / "avatar.rgb").write_bytes(quadrado.tobytes())
    print(f"avatar.rgb: {320 * 320 * 3} bytes")


def gerar_cursor() -> None:
    """Cursor do mouse: seta clássica com contorno, máscaras alpha.

    Duas máscaras 28x40 (preenchimento branco e contorno escuro),
    desenhadas 4x maiores e reduzidas para a borda ficar suave.
    """
    escala = 4
    largura, altura = 28, 40
    # Polígono da seta (ponta no canto superior esquerdo).
    pontos = [(2, 1), (2, 30), (10, 23), (15, 36), (20, 34), (15, 21), (25, 21)]
    pontos = [(x * escala, y * escala) for x, y in pontos]
    saida = RAIZ / "kernel" / "assets"
    for nome, largura_linha in (("cursor-preenchimento", 0), ("cursor-contorno", 3)):
        mascara = Image.new("L", (largura * escala, altura * escala), 0)
        desenho = ImageDraw.Draw(mascara)
        if largura_linha:
            desenho.polygon(pontos, outline=255, width=largura_linha * escala)
        else:
            desenho.polygon(pontos, fill=255)
        mascara = mascara.resize((largura, altura), Image.LANCZOS)
        (saida / f"{nome}.alpha").write_bytes(mascara.tobytes())
        print(f"{nome}.alpha: {largura * altura} bytes")



def main() -> None:
    SAIDA.mkdir(parents=True, exist_ok=True)
    logo = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else LOGO_PADRAO
    if not logo.exists():
        sys.exit(f"Logo não encontrada: {logo}")

    animacao = pathlib.Path(sys.argv[2]) if len(sys.argv) > 2 else ANIMACAO_PADRAO
    if not animacao.exists():
        sys.exit(f"Animação não encontrada: {animacao}")
    total_frames, duracoes = gerar_animacao(animacao)

    dimensoes = {
        "LOGO": gerar_logo(logo),
        "TITULO": gerar_texto("titulo", "4UOS", FONTE_BOLD, 92),
        "SUBTITULO": gerar_texto("subtitulo", "Iniciando o sistema", FONTE_LIGHT, 34),
        "DICA": gerar_texto(
            "dica",
            "Pressione Esc para ver os detalhes",
            FONTE_REGULAR,
            24,
        ),
        # Modo detalhado (Esc): título e mensagens reais do boot, uma
        # máscara por linha. Esc foi escolhido pelo criador porque
        # Ctrl+Alt+Del reinicia a máquina ou entra na BIOS.
        "DETALHE_TITULO": gerar_texto(
            "detalhe-titulo", "4UOS · modo detalhado", FONTE_BOLD, 40
        ),
    }
    linhas_detalhe = [
        "[ OK ] Firmware UEFI carregou o bootloader",
        "[ OK ] Tela GOP aberta e framebuffer pronto",
        "[ OK ] Memória do boot preparada pelo firmware",
        "[ OK ] Animação da logo carregada: 60 frames",
        "[ OK ] Teclado lido pelo Simple Text Input do UEFI",
        "[ OK ] Kernel carregado da partição EFI e pronto para assumir",
        "Pressione Esc para voltar à abertura",
    ]
    for i, linha in enumerate(linhas_detalhe, start=1):
        dimensoes[f"DETALHE_{i}"] = gerar_texto(
            f"detalhe-{i}", linha, FONTE_REGULAR, 26
        )

    linhas = [
        "// Gerado por scripts/gerar-assets.py — não editar à mão.",
        "// Dimensões (largura, altura) de cada asset embutido.",
        "// LOGO (estática) ficou como referência; a abertura usa ANIMACAO.",
        "#[allow(dead_code)]",
    ]
    for nome, (largura, altura) in dimensoes.items():
        linhas.append(f"pub const {nome}: (u32, u32) = ({largura}, {altura});")
    linhas.append(
        f"pub const ANIMACAO: (u32, u32) = ({ANIMACAO_TAMANHO}, {ANIMACAO_TAMANHO});"
    )
    linhas.append(f"pub const ANIMACAO_FRAMES: usize = {total_frames};")
    dur = ", ".join(str(d) for d in duracoes)
    linhas.append(
        f"pub const ANIMACAO_DURACOES_MS: [u16; {total_frames}] = [{dur}];"
    )
    (SAIDA / "assets.rs").write_text("\n".join(linhas) + "\n")

    gerar_fonte_kernel()
    gerar_fontes_grafico()
    gerar_avatar(logo)
    gerar_cursor()

    for arquivo in sorted(SAIDA.iterdir()):
        print(f"{arquivo.name}: {arquivo.stat().st_size} bytes")
    print("Assets gerados em bootloader/assets/")


if __name__ == "__main__":
    main()
