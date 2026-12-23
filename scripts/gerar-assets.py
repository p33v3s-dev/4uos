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
  - dica.alpha    idem, "Ctrl+Alt+Del · ver o que está acontecendo"
  - assets.rs     dimensões de cada asset, incluído pelo código Rust

Uso: scripts/gerar-assets.py [caminho-da-logo.png]
Requer: Python 3 + Pillow.
"""
import pathlib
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


def main() -> None:
    SAIDA.mkdir(parents=True, exist_ok=True)
    logo = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else LOGO_PADRAO
    if not logo.exists():
        sys.exit(f"Logo não encontrada: {logo}")

    dimensoes = {
        "LOGO": gerar_logo(logo),
        "TITULO": gerar_texto("titulo", "4UOS", FONTE_BOLD, 92),
        "SUBTITULO": gerar_texto("subtitulo", "Iniciando o sistema", FONTE_LIGHT, 34),
        "DICA": gerar_texto(
            "dica",
            "Ctrl+Alt+Del · ver o que está acontecendo",
            FONTE_REGULAR,
            24,
        ),
    }

    linhas = [
        "// Gerado por scripts/gerar-assets.py — não editar à mão.",
        "// Dimensões (largura, altura) de cada asset embutido.",
    ]
    for nome, (largura, altura) in dimensoes.items():
        linhas.append(f"pub const {nome}: (u32, u32) = ({largura}, {altura});")
    (SAIDA / "assets.rs").write_text("\n".join(linhas) + "\n")

    for arquivo in sorted(SAIDA.iterdir()):
        print(f"{arquivo.name}: {arquivo.stat().st_size} bytes")
    print("Assets gerados em bootloader/assets/")


if __name__ == "__main__":
    main()
