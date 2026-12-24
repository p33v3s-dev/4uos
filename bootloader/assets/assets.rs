// Gerado por scripts/gerar-assets.py — não editar à mão.
//
// O que é este arquivo: a "etiqueta" dos assets visuais embutidos no
// bootloader. Os pixels em si moram nos arquivos vizinhos (.alpha,
// .bin, .rgb) e são colados no binário com include_bytes!; aqui ficam
// só as DIMENSÕES de cada um, porque bytes crus sem largura/altura são
// só um monte de números: ninguém saberia onde uma linha da imagem
// termina e a próxima começa.
//
// Quem lê: bootloader/src/main.rs, que inclui este arquivo dentro do
// módulo `assets`. Quem escreve: scripts/gerar-assets.py, toda vez que
// a arte é regenerada. Editar um número aqui à mão dessincroniza a
// etiqueta dos pixels de verdade e deforma o desenho (ou lê fora do
// arquivo) — por isso a regra: mudou a arte, roda o script.
//
// Como conferir a coerência de cada constante:
// - Cada par (largura, altura) de texto corresponde a um arquivo
//   .alpha com exatamente largura*altura bytes (1 byte por pixel).
// - ANIMACAO (480, 480) é o tamanho de cada frame decodificado: o
//   buffer do frame no bootloader tem 480*480 índices de paleta.
// - ANIMACAO_DURACOES_MS tem um número por frame, na ordem: é o ritmo
//   original do GIF, e o bootloader espera esse tempo em cada frame.
// - LOGO é a logo estática de referência; a abertura usa a animação,
//   por isso o #[allow(dead_code)] silencia o aviso de "não usado"
//   sem apagar a informação.
#[allow(dead_code)]
pub const LOGO: (u32, u32) = (640, 640);
// Textos da abertura: nome, subtítulo e a dica do Esc (máscaras alpha).
pub const TITULO: (u32, u32) = (254, 74);
pub const SUBTITULO: (u32, u32) = (306, 34);
pub const DICA: (u32, u32) = (394, 31);
// Modo detalhado (Esc): título e as 7 linhas, na ordem em que aparecem.
pub const DETALHE_TITULO: (u32, u32) = (475, 39);
pub const DETALHE_1: (u32, u32) = (541, 34);
pub const DETALHE_2: (u32, u32) = (545, 35);
pub const DETALHE_3: (u32, u32) = (605, 35);
pub const DETALHE_4: (u32, u32) = (567, 35);
pub const DETALHE_5: (u32, u32) = (606, 34);
pub const DETALHE_6: (u32, u32) = (758, 34);
pub const DETALHE_7: (u32, u32) = (446, 35);
// Animação real do raio: tamanho do frame, total de frames e o tempo
// de exibição de cada um, em milissegundos (ritmo original do GIF).
pub const ANIMACAO: (u32, u32) = (480, 480);
pub const ANIMACAO_FRAMES: usize = 60;
pub const ANIMACAO_DURACOES_MS: [u16; 60] = [80, 90, 80, 80, 90, 80, 80, 90, 80, 80, 90, 80, 80, 90, 80, 80, 90, 80, 80, 90, 80, 80, 90, 80, 80, 90, 80, 80, 90, 80, 80, 90, 80, 80, 90, 80, 80, 90, 80, 80, 90, 80, 80, 90, 80, 80, 90, 80, 80, 90, 80, 80, 90, 80, 80, 90, 80, 80, 90, 80];
