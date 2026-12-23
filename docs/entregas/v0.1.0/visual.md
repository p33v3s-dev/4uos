# Visual do bootloader — tela idêntica ao conceito

A tela de abertura do bootloader agora reproduz o conceito aprovado
(`docs/conceito/conceito-4uos-v5.png`, primeira tela): fundo preto, a logo
real do P33V3S grande e centralizada, o nome **4UOS** em branco abaixo, o
subtítulo "Iniciando o sistema" em lilás e a dica
"Ctrl+Alt+Del · ver o que está acontecendo" no rodapé. Sem círculo
girando e sem desenho quadrado por código.

Prova: [`tela-inicial-v2.png`](tela-inicial-v2.png), capturada no
QEMU+OVMF. A captura anterior (`tela-inicial.png`) foi mantida intacta —
arte nunca é substituída, sempre arquivo novo.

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
3. **Dimensões** — o script também gera `bootloader/assets/assets.rs`
   com largura/altura de cada asset, para o código Rust saber o tamanho
   sem precisar adivinhar.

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
- **Animação**: a logo "respira" — o brilho oscila entre 88% e 100% em
  passos pequenos a cada 60 ms (ciclo de ~3,6 s), redesenhando só a
  região da logo e esperando com o `Stall` oficial do firmware. Sem
  círculo girando, como o conceito. Frames da animação real do raio
  ficam para a entrega da abertura animada (v0.3.0), quando o kernel
  tiver temporizador próprio.

## Tamanhos

| Peça | Tamanho |
|---|---|
| `logo.rgb` (640×640 RGB) | ~1,2 MiB |
| Máscaras de texto (3) | ~44 KiB no total |
| `bootloader.efi` | ~1,3 MiB (antes: 4,6 KiB desenhando por código) |

O binário cresce porque carrega a arte real — é o preço da beleza, e
cabe com folga na imagem FAT de 64 MiB.

## Limitações honestas

- A logo embutida é 640×640: em telas muito maiores que 1280×800 ela é
  ampliada com bilinear (suave, mas sem detalhe novo). Se um dia o alvo
  for 4K, basta regenerar com tamanho maior.
- O pulso de brilho usa espera do firmware (`Stall`): simples e correto
  para o bootloader, mas não é um temporizador de verdade — isso vem
  com o kernel.
- Ctrl+Alt+Del ainda não faz nada nesta entrega; a dica no rodapé é o
  layout do conceito, o comportamento chega na v0.3.0/v0.4.0.
