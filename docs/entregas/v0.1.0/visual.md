# Visual do bootloader — tela idêntica ao conceito

A tela de abertura do bootloader agora reproduz o conceito aprovado
(`docs/conceito/conceito-4uos-v5.png`, primeira tela): fundo preto, a logo
real do P33V3S grande e centralizada, o nome **4UOS** em branco abaixo, o
subtítulo "Iniciando o sistema" em lilás e a dica
"Pressione Esc para ver os detalhes" no rodapé (na v0.1.1 a dica era Ctrl+Alt+Del; trocada na v0.1.2 porque Ctrl+Alt+Del reinicia ou entra na BIOS). Sem círculo
girando e sem desenho quadrado por código.

Prova: [`boot-animado.gif`](boot-animado.gif) — sequência de capturas do
QEMU+OVMF mostrando a animação real rodando na tela de abertura, com a
luz avançando pelo rabo e os textos parados. As capturas anteriores
(`tela-inicial.png`, `tela-inicial-v2.png`, `boot.gif`) foram mantidas
intactas — arte nunca é substituída, sempre arquivo novo.

## Como os assets são gerados

O bootloader roda em Rust `no_std`, sem sistema operacional por baixo.
Decodificar PNG e fonte TTF lá dentro seria código pesado e cheio de
`unsafe`. Então o trabalho pesado acontece antes, no computador de
desenvolvimento, com o script versionado
[`scripts/gerar-assets.py`](../../../scripts/gerar-assets.py):

1. **Logo real** — a arte oficial do P33V3S (versão reenquadrada, cauda
   orbital inteira e fundo preto limpo, derivada de `p33v3s-logo-v2.png`)
   é recortada no conteúdo, enquadrada num quadrado preto para a cauda
   nunca ser cortada e redimensionada para 640×640 com Lanczos
   (redimensionamento de alta qualidade). Sai como pixels RGB crus em
   `bootloader/assets/logo.rgb` (~1,2 MiB).
2. **Textos suaves** — "4UOS" (Noto Sans Bold), "Iniciando o sistema"
   (Noto Sans Light) e a dica do rodapé (Noto Sans Regular) são
   renderizados da fonte TTF do sistema com anti-aliasing e
   supersampling 2×. Guardamos só a **máscara alpha** (1 byte por pixel:
   quanto de tinta cada pixel tem), em `bootloader/assets/*.alpha`.
   A cor é escolhida no bootloader.
3. **Animação real do raio** — os 60 frames do GIF oficial
   (1728×1728, ciclo de 5 s, luz contínua por todo o rabo incluindo a
   ponta) são recortados pela caixa de conteúdo de todos os frames
   juntos (cauda nunca corta, nenhum frame pula), reduzidos para
   480×480 com Lanczos e quantizados para uma **paleta compartilhada de
   256 cores** (1 byte por pixel, sem dithering para não piscar). Cada
   frame é guardado como **delta XOR** contra o anterior, comprimido
   com um **RLE simples próprio** (token 0 = sequência de pixels
   iguais; token N = N bytes literais), em
   `bootloader/assets/animacao.bin` (~4,0 MiB; cru seria ~13,2 MiB de
   índices). O script confere a ida e volta de cada frame antes de
   gravar.
4. **Dimensões e ritmo** — o script também gera
   `bootloader/assets/assets.rs` com largura/altura de cada asset e as
   durações originais de cada frame (80/90 ms), para o código Rust
   tocar a animação no ritmo certo sem adivinhar nada.

Para regenerar depois de trocar arte ou texto:

```bash
scripts/gerar-assets.py            # usa a logo oficial reenquadrada
scripts/gerar-assets.py outra.png  # ou uma arte específica
```

Requer Python 3 + Pillow. Os assets gerados são versionados junto com o
código, então compilar o bootloader não depende do script.

## Como o bootloader desenha

Em `bootloader/src/main.rs`, comentado didaticamente em português
(padrão do projeto: aprender lendo o código):

- `include_bytes!` cola os assets dentro do binário na compilação — sem
  sistema de arquivos e sem decodificador no boot.
- A logo é desenhada com **amostragem bilinear**: cada pixel da tela
  mistura os 4 pixels vizinhos da imagem original, então a escala fica
  suave, sem serrilhado nem bloco quadrado, em qualquer resolução.
- Os textos são desenhados misturando a cor com a máscara alpha sobre o
  fundo preto (**blending**), o que preserva as bordas suaves da fonte.
- **Animação real em loop**: o bootloader decodifica frame a frame
  (delta XOR + RLE, decodificador pequeno e comentado), desenha só a
  região da logo com bilinear sobre as cores da paleta e espera a
  duração original de cada frame com o `Stall` oficial do firmware:
  60 frames, 80/90 ms, ciclo de 5 s, igual ao GIF oficial. Sem círculo
  girando, como o conceito. Os textos são desenhados uma vez e ficam
  parados.

## Continuidade bootloader → kernel, igual ao Windows

No Windows, o bootloader acende a tela de abertura e o kernel mantém a
mesma animação rodando enquanto inicializa, sem piscar, até o login.
O 4UOS segue o mesmo desenho:

- O **bootloader acende** a animação assim que acorda.
- Na v0.2.0, ele carrega o kernel e entrega o **`BootInfo`**: o
  framebuffer já aceso (endereço, dimensões, passo, formato) e o
  **estado da animação** (`EstadoAnimacao`: frame atual e onde a logo
  está na tela). Os dois tipos já estão definidos e documentados no
  código, com layout `repr(C)` para bootloader e kernel concordarem
  byte a byte.
- O **kernel continua** do frame seguinte, na mesma posição, sem
  apagar a tela — uma animação só, do ligar até entrar. Quando o login
  estiver pronto, a animação para e a tela troca.

## Tamanhos

| Peça | Tamanho |
|---|---|
| `animacao.bin` (60 frames 480×480, paleta+delta+RLE) | ~4,0 MiB |
| `logo.rgb` (640×640 RGB, referência estática) | ~1,2 MiB |
| Máscaras de texto (3) | ~44 KiB no total |
| `bootloader.efi` | ~4,0 MiB (antes: 4,6 KiB desenhando por código) |

O binário cresce porque carrega a arte real — é o preço da beleza, e
cabe com folga na imagem FAT de 64 MiB.

## Limitações honestas

- A logo embutida é 640×640: em telas muito maiores que 1280×800 ela é
  ampliada com bilinear (suave, mas sem detalhe novo). Se um dia o alvo
  for 4K, basta regenerar com tamanho maior.
- O ritmo usa espera do firmware (`Stall`) somada ao tempo de desenho
  de cada frame: perto do original, mas não é um temporizador de
  verdade — isso vem com o kernel. Em emulação sem KVM, o desenho é
  mais lento e o ciclo pode passar um pouco dos 5 s.
- Os frames são 480×480 com paleta de 256 cores: nítidos no tamanho
  exibido, mas em telas muito maiores a ampliação bilinear suaviza sem
  criar detalhe novo.
- Na v0.1.1 a dica ainda não fazia nada; na v0.1.2 o **Esc** alterna o
  modo detalhado de verdade (ver docs/entregas/v0.1.2/esc-modo-detalhado.md).
