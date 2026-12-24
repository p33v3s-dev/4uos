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

Quem chama: quem desenvolve, quando a arte ou um texto muda. Não faz
parte da compilação normal: os assets gerados ficam versionados no
repositório, e o build só os embute. O que entrega, além das saídas
do bootloader acima, são os assets do KERNEL em kernel/assets/:
  - fonte.alpha / fonte.rs      atlas de glifos de célula fixa (modo
                                detalhado do kernel, com números reais)
  - fonte-<nome>.alpha / fontes.rs  fontes proporcionais do ambiente
                                gráfico, em vários tamanhos e pesos
  - avatar.rgb                  arte da logo para o círculo do login
  - cursor-*.alpha              seta do mouse (preenchimento/contorno)

A ideia central, que se repete em todas as funções: aqui, com Python e
Pillow, fazemos o trabalho pesado e delicado (abrir PNG/GIF, renderizar
fonte com suavização, quantizar cor, comprimir); lá, no bootloader e no
kernel em Rust no_std, sobra só o trabalho simples e seguro (copiar
pixel, misturar alpha, aplicar delta). Cada formato de saída foi
escolhido para o decodificador do outro lado ser pequeno e óbvio:
  - .alpha  1 byte por pixel = "quanta tinta" (0..255); a cor é
            escolhida na hora de desenhar.
  - .rgb    3 bytes por pixel (R, G, B), sem cabeçalho: as dimensões
            são combinadas à parte (assets.rs / constantes do kernel).
  - .bin    animação: paleta de 256 cores + delta XOR com RLE simples.
  - .rs     as dimensões/durações, geradas junto para nunca
            dessincronizarem dos arquivos de pixels.

Regra das artes que este script precisa respeitar: a cauda orbital da
logo nunca pode ser cortada, e a animação é a REAL do raio, com a luz
passando contínua por todo o rabo. Por isso os recortes abaixo sempre
partem da caixa de conteúdo com margem e enquadram num quadrado, em
vez de cortar num tamanho fixo que poderia comer a ponta da cauda.
"""
import pathlib
import re
import struct
import sys

from PIL import Image, ImageDraw, ImageFont

# Caminhos combinados do conjunto: RAIZ é a pasta do projeto (a pasta
# pai da pasta deste script, resolvida sem depender de onde chamaram),
# SAIDA é onde os assets do bootloader nascem, e os padrões apontam
# para a arte oficial e para as fontes Noto Sans do sistema. Os
# argumentos de linha de comando podem trocar logo e animação, mas as
# fontes são as do sistema de propósito: é a mesma família da arte e
# do conceito aprovado, e trocar a fonte mudaria todas as medidas.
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
    """Recorta a logo no conteúdo, redimensiona com Lanczos e salva RGB cru.

    Intuito: transformar a arte oficial (PNG grande, com sobra de preto
    ao redor) na logo quadrada que o bootloader embute.
    Entrada: caminho do PNG. Saída: (largura, altura) geradas, para o
    assets.rs. Efeito: escreve bootloader/assets/logo.rgb.
    Passo a passo:
    1. Abrir e converter para RGB (descarta transparência, se houver:
       o conceito é arte sobre fundo preto, e o formato .rgb não tem
       canal de transparência).
    2. Achar a caixa do conteúdo: converter para cinza e limiarizar
       (point: acima de 12 vira branco, o resto preto) separa "arte" de
       "fundo quase preto"; getbbox devolve o retângulo que abraça o
       que não é fundo. O limiar 12 ignora ruído de compressão no preto
       sem comer o brilho fraco da ponta da cauda.
    3. Recortar com margem de 24 px ao redor da caixa, sem passar das
       bordas da imagem (os max/min): a margem é o respiro que garante
       a cauda inteira, sem encostar no corte.
    4. Enquadrar num quadrado preto, colando a arte centralizada: se o
       recorte não for quadrado, o quadrado evita deformar a logo ao
       redimensionar (esticar só um eixo achataria a esfera).
    5. Redimensionar para 640x640 com Lanczos, o filtro de redução de
       maior qualidade do Pillow: é o que mantém a borda da esfera e o
       brilho do rabo suaves, sem serrilhado. Filtro barato aqui viraria
       defeito visível na tela de abertura.
    6. Gravar os bytes crus (tobytes): R,G,B,R,G,B... sem cabeçalho.
    """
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

    Intuito: transformar uma frase ("4UOS", "Iniciando o sistema"...)
    numa máscara que o bootloader carimba na cor que quiser.
    Entradas: nome do arquivo de saída, o texto, o arquivo da fonte e o
    tamanho em pixels. Saída: (largura, altura) da máscara, para o
    assets.rs. Efeito: escreve bootloader/assets/<nome>.alpha.
    Por que só a máscara, e não o texto já colorido? Porque a mesma
    máscara serve para qualquer cor (branco, lilás...) e ocupa 1 byte
    por pixel em vez de 3. E por que pré-renderizar, em vez de o
    bootloader desenhar a letra? Porque renderizar fonte de verdade
    (curvas, suavização, espaçamento) é um programa inteiro; aqui o
    Pillow faz isso uma vez, e lá sobra só misturar pixel.
    Passo a passo:
    1. Supersampling 2x: desenhar o texto no dobro do tamanho e depois
       reduzir com Lanczos. As bordas das letras ganham degraus de
       cinza mais finos do que desenhando direto no tamanho final —
       é a diferença entre fonte suave e fonte serrilhada.
    2. Medir o texto com textbbox numa imagem descartável de 1x1: a
       caixa diz onde a tinta realmente fica, incluindo os deslocamentos
       que a fonte aplica (letras como "g" descem abaixo da linha).
       Sem medir, o texto sairia cortado ou torto na máscara.
    3. Criar a máscara preta (modo "L", 1 byte por pixel) com uma
       folga de 8 px ao redor, e desenhar o texto em branco (255)
       compensando o deslocamento da caixa: o (4*escala - caixa[0])
       recentra a tinta dentro da folga.
    4. Reduzir para o tamanho final e gravar os bytes crus. O tamanho
       devolvido é o da máscara FINAL, que é o que o bootloader usa
       para saber onde cada linha de pixels termina.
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

    Intuito: encolher o delta de um frame. Entrada: os bytes do delta
    (XOR contra o frame anterior). Saída: os bytes comprimidos, no
    formato que o decodificador do bootloader lê. Sem efeito colateral.
    Por que este RLE tão simples, e não um ZIP de verdade? Porque quem
    descomprime é o bootloader, sem biblioteca: um formato que se
    decodifica em ~30 linhas vale mais que alguns KB a menos. E o delta
    ajuda muito: onde nada mudou o byte é zero, e numa animação de luz
    andando no rabo, a maior parte do quadro não muda entre frames.
    Como a expressão regular separa os trechos (a parte não óbvia):
      \x00{4,}                         uma sequência de 4+ zeros: vira
                                        token de zeros (custa 3 bytes
                                        para representar muitos pixels);
      (?:[^\x00]|\x00{1,3}(?=[^\x00]))+  todo o resto: bytes não-zero e
                                        sequências curtas de 1 a 3 zeros
                                        seguidas de byte não-zero. O
                                        (?=...) é uma "espiada": exige
                                        um byte não-zero depois dos
                                        zeros sem consumi-lo. Sem isso,
                                        zeros curtos no meio dos
                                        literais virariam token próprio
                                        e gastariam mais do que economizam.
    Os limites 65535 e 255 são os tetos de cada token: a contagem de
    zeros cabe num u16 (2 bytes) e a de literais num u8 (1 byte).
    Trecho maior que o teto é fatiado em vários tokens seguidos — o
    decodificador nem percebe, porque só segue lendo tokens em ordem.
    struct.pack("<H", n) grava o número em 2 bytes little-endian, a
    ordem que o x86 e o decodificador Rust esperam.    """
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
    """Espelho do decodificador Rust, só para conferir a ida e volta.

    Intuito: desfazer _codificar_delta aqui mesmo, para provar que o
    formato está certo antes de gravar o arquivo. Entradas: bytes
    comprimidos e o tamanho esperado. Saída: o delta reconstruído.
    O assert final confere o tamanho: se a ida e volta não fechar, o
    script para com erro em vez de gerar um animacao.bin que só
    quebraria na tela de abertura, longe daqui. Conferir na geração é
    barato; depurar no boot, nem um pouco.
    """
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

    Intuito: converter o GIF oficial no animacao.bin embutível.
    Entrada: caminho do GIF. Saída: (total de frames, durações em ms),
    para o assets.rs. Efeito: escreve bootloader/assets/animacao.bin.
    Os passos que merecem explicação além do resumo acima:
    - gif.seek(i) anda frame a frame; convert("RGB").copy() congela cada
      frame numa imagem própria (sem o copy, todos apontariam para o
      frame atual do GIF e sairiam iguais). A duração vem dos metadados
      do GIF, com 80 ms de reserva se algum frame não declarar a sua:
      é o ritmo original da arte, preservado frame a frame.
    - A caixa de conteúdo é a UNIÃO de todos os frames, recortada uma
      vez só. Recortar cada frame pela sua própria caixa faria a logo
      "pular" de posição conforme a luz anda; com a caixa única, todos
      os frames compartilham o mesmo enquadramento e a cauda inteira
      cabe em todos eles.
    - A paleta compartilhada nasce de uma montagem 4x4 com frames
      espalhados pelo ciclo (de 4 em 4): assim as 256 cores enxergam
      todas as fases da luz no rabo. Paleta tirada de um frame só
      deixaria outros frames sem as cores de que precisam. O método
      MEDIANCUT reparte o espaço de cores onde há mais pixels, que é
      onde a fidelidade importa. Sem dithering (dither=NONE): o ruído
      pontilhado que ele cria mudaria a cada frame, piscando na tela e
      destruindo os zeros do delta (comprimiria muito pior).
    - Quantizar troca cada pixel de 3 bytes por 1 byte de índice na
      paleta. É esse índice que o delta compara: pixel igual ao frame
      anterior vira zero no XOR.
    - O XOR é feito com inteiros gigantes (int.from_bytes): o Python
      trata os 230400 bytes como um número só e faz o XOR de uma vez,
      em código nativo rápido, em vez de um laço byte a byte lento.
      O resultado é idêntico; só muda a velocidade de gerar.
    - Cada frame gravado começa com o tamanho comprimido (u32): é o
      que permite ao decodificador saber onde um frame termina e o
      próximo começa, lendo em sequência, sem índice separado.
    - Antes de gravar, cada frame passa pela ida e volta completa
      (comprimir, descomprimir, aplicar o delta) e um assert compara
      com o original. Se qualquer byte divergir, nada é gravado.    """
    # Passo 1: ler todos os frames e durações do GIF (ver docstring).
    gif = Image.open(caminho)
    frames, duracoes = [], []
    for i in range(gif.n_frames):
        gif.seek(i)
        frames.append(gif.convert("RGB").copy())
        duracoes.append(int(gif.info.get("duration") or 80))

    # Passo 2: caixa de conteúdo única para o ciclo inteiro.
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

    # Passo 3: recortar, enquadrar no quadrado preto e reduzir cada
    # frame para 480x480 com Lanczos (qualidade máxima de redução).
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

    # Passo 4: paleta compartilhada de 256 cores (ver docstring).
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

    # Passo 5: o arquivo começa pela paleta (256 cores x 3 bytes) e
    # cada frame entra como delta contra o anterior. O "anterior" do
    # primeiro frame é uma tela toda zero — por isso o bootloader zera
    # o buffer antes de decodificar o frame 0 de cada ciclo. Os dois
    # lados precisam concordar nisso, ou o primeiro frame sai errado.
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


# ---------------------------------------------------------------------------
# Assets do kernel: fonte, avatar e cursor
# ---------------------------------------------------------------------------
# Daqui para baixo, as saídas vão para kernel/assets/, não para o
# bootloader. O princípio é o mesmo (trabalho pesado aqui, carimbo
# simples lá), mas o kernel precisa de peças que o bootloader não usa:
# texto com números reais (fonte por caractere), o avatar do login e o
# cursor do mouse. Todas as máscaras abaixo seguem o mesmo formato
# .alpha de 1 byte por pixel, e os arquivos .rs gerados junto guardam
# as medidas para os dois lados nunca dessincronizarem.
#
# Caracteres que o kernel sabe escrever na tela (modo detalhado).
# A ordem importa: o kernel acha o glifo pelo índice neste texto, que
# também é gerado em kernel/assets/fonte.rs para os dois concordarem.
# A ORDEM desta lista é um contrato: o glifo de cada caractere mora no
# atlas na posição do índice dele aqui, e o kernel acha a letra pelo
# índice. Reordenar a lista sem regenerar os atlas (e o fonte.rs, que
# carrega a mesma lista para o kernel) trocaria todas as letras de
# lugar. Caractere novo entra no FIM, para os índices antigos não
# mudarem. A lista cobre o ASCII imprimível, os acentos do português e
# alguns símbolos da interface (· — ● → ← ✓ °).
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

    Intuito: gerar o atlas de glifos de célula fixa do kernel.
    Entradas: nenhuma (usa CARACTERES_KERNEL e a fonte do sistema).
    Saída: nenhuma. Efeitos: escreve kernel/assets/fonte.alpha (as
    máscaras, uma atrás da outra) e fonte.rs (célula e lista de
    caracteres, para o kernel achar cada glifo pelo índice).
    Como o conjunto funciona:
    - Célula fixa de 14x26: todo caractere ocupa o mesmo retângulo,
      como numa máquina de escrever. É o formato certo para o modo
      detalhado/log, onde as colunas precisam alinhar (números um
      embaixo do outro). Para o ambiente gráfico, ver as fontes
      proporcionais abaixo.
    - Supersampling 2x, igual aos textos do bootloader: desenha no
      dobro e reduz com Lanczos, para a borda ficar suave.
    - Cada glifo é centralizado na célula usando a caixa real da tinta
      (textbbox): sem isso, letras estreitas como "i" ficariam coladas
      num canto e largas como "m" estourariam a célula.
    - O atlas é a concatenação das máscaras, sem cabeçalho: o kernel
      calcula o endereço do glifo i como i * 14 * 26. Simples assim
      porque a célula é fixa — é a vantagem deste formato.
    - Ao gravar a lista de caracteres no fonte.rs, escapamos primeiro a
      barra invertida e depois as aspas: nesta ordem, porque escapar as
      aspas primeiro criaria barras novas que seriam escapadas de novo,
      corrompendo a lista. Detalhe pequeno que quebra a compilação do
      kernel se inverter.    """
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
    """Gera um atlas proporcional por tamanho/peso em kernel/assets/.

    Intuito: gerar as fontes de verdade do ambiente gráfico (login,
    área de trabalho, janela), uma por tamanho/peso da lista
    FONTES_GRAFICO. Efeitos: escreve kernel/assets/fonte-<nome>.alpha
    para cada uma e fontes.rs com altura e larguras de avanço.
    Diferença para a fonte de célula fixa: aqui cada caractere tem a
    SUA largura (o "i" é estreito, o "m" é largo), como num editor de
    texto. Isso obriga guardar, além das máscaras, a largura de avanço
    de cada glifo — quanto o cursor anda depois de escrever a letra.
    Como o conjunto funciona:
    - getmetrics devolve subida e descida da fonte (quanto ela sobe
      acima e desce abaixo da linha de base); a altura da linha é a
      soma, mais uma folga de 4 px. Todas as máscaras de uma fonte têm
      essa altura, para as letras de uma linha alinharem.
    - getlength mede o avanço real de cada caractere na fonte; é esse
      número (arredondado, mínimo 1 para o espaço não sumir) que vira a
      largura da máscara e o avanço guardado no fontes.rs.
    - anchor="la" desenha com a esquerda e a linha do topo alinhadas:
      todos os glifos compartilham a mesma linha de base, então "a" e
      "g" (que desce) sentam na mesma linha ao serem carimbados lado a
      lado. Sem âncora comum, cada letra flutuaria numa altura.
    - Como as larguras variam, o atlas NÃO é endereçável por conta
      simples: o kernel soma as larguras dos glifos anteriores para
      achar o começo de cada um (ou pré-calcula os deslocamentos).
      É o preço da fonte proporcional — pago uma vez, na inicialização.
    - Supersampling 2x em tudo, pelo mesmo motivo de sempre: borda
      suave, nada de letra quadrada.
    """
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

    Intuito: gerar o avatar do login a partir da arte real.
    Entrada: caminho do PNG da logo. Saída: nenhuma. Efeito: escreve
    kernel/assets/avatar.rgb (320x320, RGB cru).
    É o mesmo recorte da logo da abertura (caixa de conteúdo, margem,
    quadrado), com duas diferenças pensadas para o login:
    - Respiro extra de 12% ao redor: o kernel recorta um CÍRCULO desta
      imagem, e o círculo come os cantos. Sem o respiro, a ponta da
      cauda orbital — que mora perto da borda — seria cortada pelo
      recorte circular, violando a regra das artes.
    - O fundo do quadrado é um roxo bem escuro (5, 2, 16), o tom do
      ambiente gráfico, em vez de preto puro: o avatar senta sobre o
      fundo do login sem uma caixa preta destoando ao redor do círculo.    """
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

    Intuito: gerar as máscaras da seta do mouse.
    Entradas/saída: nenhuma. Efeitos: escreve cursor-preenchimento.alpha
    e cursor-contorno.alpha em kernel/assets/ (28x40 cada).
    Por que duas máscaras? A seta clássica é branca com contorno
    escuro, para enxergar sobre qualquer fundo. Guardando preenchimento
    e contorno separados, o kernel carimba primeiro o contorno na cor
    escura e depois o miolo em branco — e pode trocar as cores sem
    regenerar asset. O polígono é a silhueta da seta, com a ponta no
    canto superior esquerdo: é a ponta que marca a posição exata do
    clique, então ela fica no (0,0) da máscara e o kernel desenha a
    máscara com o canto na posição do mouse, sem deslocamento.
    Desenhar 4x maior e reduzir com Lanczos (supersampling 4x, mais
    que o 2x dos textos) porque a seta é pequena e cheia de diagonal:
    é onde o serrilhado mais aparece.    """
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
    """Orquestra a geração de todos os assets, na ordem combinada.

    Intuito: ser o único ponto de entrada do script — conferir as
    entradas, gerar cada asset e fechar com o inventário do que nasceu.
    Entradas: argumentos opcionais de logo e animação (sys.argv), com
    os caminhos oficiais como padrão. Saída: nenhuma; efeitos: escreve
    todos os arquivos em bootloader/assets/ e kernel/assets/, e imprime
    o tamanho de cada um.
    Passo a passo e porquês:
    1. Criar a pasta de saída se não existir (parents=True cria as
       pastas do caminho inteiro; exist_ok=True não reclama se já há).
    2. Conferir que logo e animação existem ANTES de gerar qualquer
       coisa: falhar no meio deixaria metade dos assets novos e metade
       velhos, uma mistura difícil de perceber. sys.exit com mensagem
       clara encerra sem gerar nada.
    3. Gerar a animação primeiro (é a peça mais pesada e a que confere
       a ida e volta dos frames) e depois logo e textos, guardando as
       dimensões de cada um no dicionário `dimensoes`.
    4. As linhas do modo detalhado são geradas em laço, numeradas a
       partir de 1 (enumerate com start=1), casando com os nomes
       DETALHE_1..7 que o bootloader espera, na ordem da tela.
    5. Escrever o assets.rs a partir das dimensões medidas — nunca de
       números digitados à mão — para a etiqueta sempre bater com os
       pixels. A ordem do dicionário é a ordem das constantes no
       arquivo (dicionário do Python preserva a ordem de inserção).
    6. Gerar os assets do kernel (fonte, fontes gráficas, avatar,
       cursor) e imprimir o inventário final com tamanhos, para quem
       rodou conferir de olho se algo saiu do tamanho esperado.
    """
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

    # O cabeçalho didático do assets.rs nasce aqui, no gerador: se os
    # comentários morassem só no arquivo gerado, a próxima regeneração
    # os apagaria. Quem lê o assets.rs precisa entender o que ele é
    # sem abrir este script, então a explicação viaja junto.
    linhas = [
        "// Gerado por scripts/gerar-assets.py — não editar à mão.",
        "//",
        "// O que é este arquivo: a \"etiqueta\" dos assets visuais embutidos no",
        "// bootloader. Os pixels em si moram nos arquivos vizinhos (.alpha,",
        "// .bin, .rgb) e são colados no binário com include_bytes!; aqui ficam",
        "// só as DIMENSÕES de cada um, porque bytes crus sem largura/altura são",
        "// só um monte de números: ninguém saberia onde uma linha da imagem",
        "// termina e a próxima começa.",
        "//",
        "// Quem lê: bootloader/src/main.rs, que inclui este arquivo dentro do",
        "// módulo `assets`. Quem escreve: scripts/gerar-assets.py, toda vez que",
        "// a arte é regenerada. Editar um número aqui à mão dessincroniza a",
        "// etiqueta dos pixels de verdade e deforma o desenho (ou lê fora do",
        "// arquivo) — por isso a regra: mudou a arte, roda o script.",
        "//",
        "// Como conferir a coerência de cada constante:",
        "// - Cada par (largura, altura) de texto corresponde a um arquivo",
        "//   .alpha com exatamente largura*altura bytes (1 byte por pixel).",
        "// - ANIMACAO (480, 480) é o tamanho de cada frame decodificado: o",
        "//   buffer do frame no bootloader tem 480*480 índices de paleta.",
        "// - ANIMACAO_DURACOES_MS tem um número por frame, na ordem: é o ritmo",
        "//   original do GIF, e o bootloader espera esse tempo em cada frame.",
        "// - LOGO é a logo estática de referência; a abertura usa a animação,",
        "//   por isso o #[allow(dead_code)] silencia o aviso de \"não usado\"",
        "//   sem apagar a informação.",
        "#[allow(dead_code)]",
    ]
    # Comentários de grupo no assets.rs, para quem lê saber o que cada
    # bloco de constantes desenha sem caçar no bootloader.
    grupos = {
        "TITULO": "// Textos da abertura: nome, subtítulo e a dica do Esc (máscaras alpha).",
        "DETALHE_TITULO": "// Modo detalhado (Esc): título e as 7 linhas, na ordem em que aparecem.",
    }
    for nome, (largura, altura) in dimensoes.items():
        if nome in grupos:
            linhas.append(grupos[nome])
        linhas.append(f"pub const {nome}: (u32, u32) = ({largura}, {altura});")
    linhas.append(
        "// Animação real do raio: tamanho do frame, total de frames e o tempo"
    )
    linhas.append(
        "// de exibição de cada um, em milissegundos (ritmo original do GIF)."
    )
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


# Esta guarda é o padrão do Python para "só rode se este arquivo for o
# programa principal": ao executar o script direto, main() roda; se um
# dia outro código importar este arquivo como biblioteca, nada é gerado
# por acidente na importação.
if __name__ == "__main__":
    main()
