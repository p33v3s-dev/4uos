// =====================================================================
// ATENÇÃO — arquivo gerado: os VALORES abaixo são produzidos por
// scripts/gerar-assets.py. Não edite os números à mão: a próxima
// geração sobrescreve tudo, inclusive estes comentários. Para mudar
// tamanhos ou pesos, mude o script e gere de novo.
//
// Como ler cada fonte (ex.: FONTE_NORMAL):
// - *_ALTURA: altura da linha em pixels; toda máscara de glifo desta
//   fonte tem exatamente essa altura.
// - *_LARGURAS: largura de avanço de cada caractere, na ordem de
//   CARACTERES (kernel/assets/fonte.rs) — quanto o cursor anda depois
//   de desenhar aquele caractere. Fonte proporcional: "i" avança
//   pouco, "m" avança muito, e é isso que dá o aspecto de texto real.
// - As máscaras alpha em si moram nos arquivos fonte-*.alpha ao lado,
//   concatenadas sem separadores: o glifo i começa na soma das áreas
//   (largura × altura) dos glifos anteriores e cada byte é a tinta
//   daquele pixel (0 = transparente, 255 = cor cheia), que é o
//   anti-aliasing da letra.
// Quem lê: drivers/tela.rs (struct Fonte), para medir e desenhar texto.
// =====================================================================
// Gerado por scripts/gerar-assets.py — não editar à mão.
// Fontes proporcionais do ambiente gráfico: uma máscara alpha
// por caractere (ordem de CARACTERES), largura de avanço própria.
pub const FONTE_PEQUENA_ALTURA: u32 = 25;
pub const FONTE_PEQUENA_LARGURAS: [u8; 126] = [4, 4, 6, 10, 9, 12, 11, 3, 4, 4, 8, 9, 4, 5, 4, 6, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 4, 4, 9, 9, 9, 7, 13, 10, 10, 9, 11, 8, 8, 11, 11, 5, 4, 9, 8, 14, 11, 12, 9, 12, 9, 8, 8, 11, 9, 14, 9, 8, 9, 5, 6, 5, 9, 7, 4, 8, 9, 7, 9, 8, 5, 9, 9, 4, 4, 8, 4, 14, 9, 9, 9, 9, 6, 7, 5, 9, 8, 12, 8, 8, 7, 6, 8, 6, 9, 8, 8, 8, 8, 8, 8, 4, 9, 9, 9, 9, 7, 10, 10, 10, 10, 8, 8, 5, 12, 12, 12, 11, 9, 4, 15, 9, 9, 9, 9, 6];
pub const FONTE_NORMAL_ALTURA: u32 = 30;
pub const FONTE_NORMAL_LARGURAS: [u8; 126] = [5, 5, 8, 12, 11, 16, 14, 4, 6, 6, 10, 11, 5, 6, 5, 7, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 5, 5, 11, 11, 11, 8, 17, 12, 12, 12, 14, 11, 10, 14, 14, 6, 5, 12, 10, 17, 14, 15, 11, 15, 12, 10, 11, 14, 11, 18, 11, 11, 11, 6, 7, 6, 11, 8, 5, 11, 12, 9, 12, 11, 7, 12, 12, 5, 5, 10, 5, 18, 12, 11, 12, 12, 8, 9, 7, 12, 10, 15, 10, 10, 9, 7, 10, 7, 11, 11, 11, 11, 11, 11, 11, 5, 11, 11, 11, 12, 9, 12, 12, 12, 12, 11, 11, 6, 15, 15, 15, 14, 12, 5, 19, 11, 11, 11, 11, 8];
pub const FONTE_LEVE_ALTURA: u32 = 30;
pub const FONTE_LEVE_LARGURAS: [u8; 126] = [5, 5, 7, 12, 11, 15, 14, 4, 5, 5, 10, 11, 4, 6, 5, 7, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 5, 5, 11, 11, 11, 8, 17, 12, 12, 12, 14, 11, 10, 14, 14, 6, 5, 11, 10, 17, 14, 15, 11, 15, 11, 10, 10, 14, 11, 17, 10, 10, 11, 6, 7, 6, 11, 8, 5, 10, 11, 9, 11, 10, 6, 11, 11, 4, 4, 9, 4, 17, 11, 11, 11, 11, 7, 9, 6, 11, 9, 14, 10, 9, 9, 7, 10, 7, 11, 10, 10, 10, 10, 10, 10, 4, 11, 11, 11, 11, 9, 12, 12, 12, 12, 11, 11, 6, 15, 15, 15, 14, 12, 5, 19, 11, 11, 11, 11, 8];
pub const FONTE_MEDIA_ALTURA: u32 = 36;
pub const FONTE_MEDIA_LARGURAS: [u8; 126] = [6, 6, 9, 15, 13, 19, 17, 5, 7, 7, 13, 13, 6, 7, 6, 9, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 6, 6, 13, 13, 13, 10, 21, 15, 15, 15, 17, 13, 12, 17, 17, 8, 6, 14, 12, 21, 17, 18, 14, 18, 14, 13, 13, 17, 14, 21, 13, 13, 13, 8, 9, 8, 13, 10, 6, 13, 14, 11, 14, 13, 8, 14, 14, 6, 6, 12, 6, 22, 14, 14, 14, 14, 10, 11, 8, 14, 12, 18, 12, 12, 11, 9, 13, 9, 13, 13, 13, 13, 13, 13, 13, 6, 14, 14, 14, 14, 11, 15, 15, 15, 15, 13, 13, 8, 18, 18, 18, 17, 15, 6, 23, 14, 14, 14, 14, 10];
pub const FONTE_NEGRITO_ALTURA: u32 = 33;
pub const FONTE_NEGRITO_LARGURAS: [u8; 126] = [5, 6, 10, 14, 12, 19, 16, 6, 7, 7, 11, 12, 6, 7, 6, 9, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 6, 6, 12, 12, 12, 10, 19, 14, 14, 13, 16, 12, 12, 15, 16, 8, 7, 14, 12, 20, 17, 17, 13, 17, 14, 12, 12, 16, 14, 20, 14, 13, 12, 7, 9, 7, 12, 9, 8, 13, 13, 11, 13, 12, 8, 13, 14, 6, 6, 13, 6, 21, 14, 13, 13, 13, 10, 10, 9, 14, 12, 18, 12, 12, 10, 8, 12, 8, 12, 13, 13, 13, 13, 12, 12, 6, 13, 13, 13, 14, 11, 14, 14, 14, 14, 12, 12, 8, 17, 17, 17, 16, 13, 6, 21, 13, 13, 13, 13, 9];
pub const FONTE_TITULO_ALTURA: u32 = 56;
pub const FONTE_TITULO_LARGURAS: [u8; 126] = [10, 11, 18, 25, 22, 34, 28, 10, 13, 13, 21, 22, 11, 12, 11, 16, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 11, 11, 22, 22, 22, 18, 34, 26, 26, 24, 28, 21, 21, 28, 29, 15, 13, 25, 21, 36, 31, 30, 24, 30, 25, 21, 22, 29, 25, 37, 25, 24, 22, 13, 16, 13, 22, 16, 14, 23, 24, 20, 24, 22, 15, 24, 25, 12, 12, 24, 12, 37, 25, 24, 24, 24, 17, 19, 16, 25, 22, 33, 22, 22, 19, 15, 21, 15, 22, 23, 23, 23, 23, 22, 22, 12, 24, 24, 24, 25, 20, 26, 26, 26, 26, 21, 21, 15, 30, 30, 30, 29, 24, 11, 38, 23, 23, 23, 23, 16];
pub const FONTE_GRANDE_ALTURA: u32 = 89;
pub const FONTE_GRANDE_LARGURAS: [u8; 126] = [16, 18, 29, 40, 35, 56, 46, 16, 21, 21, 34, 35, 18, 20, 18, 26, 35, 35, 35, 35, 35, 35, 35, 35, 35, 35, 18, 18, 35, 35, 35, 30, 56, 43, 42, 39, 46, 35, 34, 45, 47, 24, 21, 41, 35, 58, 50, 49, 39, 49, 41, 34, 36, 47, 40, 60, 41, 39, 36, 21, 26, 21, 35, 25, 22, 37, 39, 32, 39, 37, 24, 39, 41, 19, 19, 38, 19, 61, 41, 38, 39, 39, 28, 31, 27, 41, 35, 53, 36, 35, 30, 24, 34, 24, 35, 37, 37, 37, 37, 37, 37, 19, 38, 38, 38, 41, 32, 43, 43, 43, 43, 35, 35, 24, 49, 49, 49, 47, 39, 18, 62, 37, 37, 37, 37, 27];
