//! A tela do kernel: desenho direto no framebuffer que o bootloader
//! deixou aceso.
//!
//! O que é o framebuffer? É a memória de pixels da placa de vídeo: cada
//! posição guarda a cor de um pixel da tela, 4 bytes por pixel. O
//! bootloader obteve esse endereço do firmware (protocolo GOP) e o
//! entregou no `BootInfo`. Depois que os boot services encerram, o
//! framebuffer continua válido — é assim que o kernel desenha sem
//! firmware nenhum por baixo.
//!
//! Aqui moram: a escrita de pixel (única porta de saída gráfica), o
//! preenchimento de fundo, o desenho de um frame da animação da logo
//! (mesmo algoritmo bilinear do bootloader, para a transição ser
//! invisível) e a escrita de texto com a fonte suave pré-renderizada
//! (atlas de glifos em `kernel/assets/fonte.alpha`, gerado por
//! scripts/gerar-assets.py — bordas com anti-aliasing, nada quadrado).

use comum::BootInfo;

/// Uma cor RGB de 8 bits por canal.
#[derive(Clone, Copy)]
pub struct Cor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

pub const PRETO: Cor = Cor { r: 0, g: 0, b: 0 };
pub const BRANCO: Cor = Cor {
    r: 0xf7,
    g: 0xf4,
    b: 0xff,
};
pub const LILAS: Cor = Cor {
    r: 0xc9,
    g: 0xb8,
    b: 0xe8,
};
pub const ROXO_SUAVE: Cor = Cor {
    r: 0x9d,
    g: 0x8c,
    b: 0xc7,
};
/// Verde suave do "[ OK ]" das mensagens de boot, como no Linux.
pub const VERDE_OK: Cor = Cor {
    r: 0x7d,
    g: 0xe8,
    b: 0xa8,
};

/// A tela: endereço e geometria do framebuffer herdado do bootloader.
pub struct Tela {
    base: *mut u32,
    pub largura: u32,
    pub altura: u32,
    /// Pixels por linha na memória (pode ser maior que a largura visível).
    passo: u32,
    formato_bgr: bool,
}

impl Tela {
    /// Monta a tela a partir do `BootInfo` que o bootloader entregou.
    /// Não apaga nada: a abertura continua exatamente como estava.
    pub fn do_boot_info(info: &BootInfo) -> Tela {
        Tela {
            base: info.frame_buffer_base as *mut u32,
            largura: info.largura,
            altura: info.altura,
            passo: info.passo,
            formato_bgr: info.formato_bgr == 1,
        }
    }

    /// Escreve um único pixel na tela, na posição (x, y).
    /// Tudo que o kernel mostra passa por aqui, pixel a pixel, direto
    /// na memória de vídeo.
    pub fn escrever(&self, x: u32, y: u32, cor: Cor) {
        if x >= self.largura || y >= self.altura {
            return;
        }
        let (r, g, b) = (cor.r as u32, cor.g as u32, cor.b as u32);
        let valor = if self.formato_bgr {
            b | (g << 8) | (r << 16)
        } else {
            r | (g << 8) | (b << 16)
        };
        let indice = (y * self.passo + x) as usize;
        // SAFETY: x/y foram recortados para dentro da área visível do
        // framebuffer que o bootloader entregou no BootInfo, 4 bytes
        // por pixel, e o framebuffer GOP continua válido após a saída
        // dos boot services (garantia da especificação UEFI).
        unsafe {
            core::ptr::write_volatile(self.base.add(indice), valor);
        }
    }

    /// Pinta a tela inteira de uma cor só (o fundo preto do conceito).
    pub fn preencher(&self, cor: Cor) {
        for y in 0..self.altura {
            for x in 0..self.largura {
                self.escrever(x, y, cor);
            }
        }
    }

    /// Desenha um frame da animação da logo, escalado para `destino` px,
    /// com amostragem bilinear (suave, sem serrilhado).
    ///
    /// É o MESMO desenho que o bootloader fazia, na mesma posição e
    /// tamanho vindos do `BootInfo`: por isso a passagem de controle
    /// não pisca — o kernel só desenha o frame seguinte por cima.
    /// `indices` é o frame decodificado (1 byte por pixel, índice na
    /// paleta de 256 cores RGB).
    pub fn frame_da_logo(
        &self,
        paleta: &[u8],
        indices: &[u8],
        origem: (u32, u32),
        centro_x: i32,
        topo: i32,
        destino: u32,
    ) {
        let (origem_l, origem_a) = origem;
        let inicio_x = centro_x - destino as i32 / 2;
        // Cor RGB de um pixel do frame, via paleta.
        let cor = |x: usize, y: usize| -> [u32; 3] {
            let indice = indices[y * origem_l as usize + x] as usize;
            [
                paleta[indice * 3] as u32,
                paleta[indice * 3 + 1] as u32,
                paleta[indice * 3 + 2] as u32,
            ]
        };
        for dy in 0..destino {
            // Coordenada na imagem original, em ponto fixo (x256).
            let oy = (dy * origem_a * 256 / destino).min((origem_a - 1) * 256);
            let (y0, fy) = ((oy / 256) as usize, (oy % 256) as u32);
            let y1 = (y0 + 1).min(origem_a as usize - 1);
            for dx in 0..destino {
                let ox = (dx * origem_l * 256 / destino).min((origem_l - 1) * 256);
                let (x0, fx) = ((ox / 256) as usize, (ox % 256) as u32);
                let x1 = (x0 + 1).min(origem_l as usize - 1);
                let (c00, c10, c01, c11) = (cor(x0, y0), cor(x1, y0), cor(x0, y1), cor(x1, y1));
                let mut canais = [0u8; 3];
                for c in 0..3 {
                    let cima = c00[c] * (256 - fx) + c10[c] * fx;
                    let baixo = c01[c] * (256 - fx) + c11[c] * fx;
                    canais[c] = ((cima * (256 - fy) + baixo * fy) / 65536).min(255) as u8;
                }
                let x = inicio_x + dx as i32;
                let y = topo + dy as i32;
                if x >= 0 && y >= 0 {
                    self.escrever(
                        x as u32,
                        y as u32,
                        Cor {
                            r: canais[0],
                            g: canais[1],
                            b: canais[2],
                        },
                    );
                }
            }
        }
    }

    /// Desenha um texto a partir de uma máscara alpha pré-renderizada
    /// (os textos fixos da abertura: nome, subtítulo, dica), com a cor
    /// misturada sobre o fundo preto — bordas suaves, nada quadrado.
    pub fn texto_mascara(
        &self,
        mascara: &[u8],
        dimensoes: (u32, u32),
        centro_x: i32,
        topo: i32,
        cor: Cor,
    ) {
        let inicio_x = centro_x - dimensoes.0 as i32 / 2;
        let (largura, altura) = dimensoes;
        for y in 0..altura {
            for x in 0..largura {
                let alpha = mascara[(y * largura + x) as usize] as u32;
                if alpha == 0 {
                    continue;
                }
                let misturar = |canal: u8| (canal as u32 * alpha / 255) as u8;
                let px = inicio_x + x as i32;
                let py = topo + y as i32;
                if px >= 0 && py >= 0 {
                    self.escrever(
                        px as u32,
                        py as u32,
                        Cor {
                            r: misturar(cor.r),
                            g: misturar(cor.g),
                            b: misturar(cor.b),
                        },
                    );
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Fonte suave do kernel (atlas de glifos pré-renderizado)
// ---------------------------------------------------------------------------

mod fonte {
    include!("../assets/fonte.rs");
}

/// Atlas de glifos: uma máscara alpha por caractere, na ordem de
/// `fonte::CARACTERES`, gerado por scripts/gerar-assets.py a partir da
/// Noto Sans com anti-aliasing.
const FONTE_ALPHA: &[u8] = include_bytes!("../assets/fonte.alpha");

/// Largura em pixels de um texto escrito com a fonte do kernel
/// (célula fixa por caractere, contando caracteres, não bytes).
pub fn largura_texto(texto: &str) -> u32 {
    texto.chars().count() as u32 * fonte::CELULA.0
}

/// Escreve um texto qualquer na tela, caractere a caractere, a partir
/// do canto esquerdo (`inicio_x`, `topo`). É assim que o kernel mostra
/// mensagens com números reais: memória, hora, resolução.
///
/// Caractere fora do atlas vira espaço: melhor um buraco visível do que
/// lixo na tela. O fundo é o preto do conceito, então a mistura do
/// alpha é só escalar a cor.
pub fn escrever_texto(tela: &Tela, texto: &str, inicio_x: i32, topo: i32, cor: Cor) {
    let (celula_l, celula_a) = fonte::CELULA;
    let mut x = inicio_x;
    for caractere in texto.chars() {
        if let Some(indice) = fonte::CARACTERES.chars().position(|c| c == caractere) {
            let glifo =
                &FONTE_ALPHA[indice * (celula_l * celula_a) as usize..][..(celula_l * celula_a) as usize];
            for gy in 0..celula_a {
                for gx in 0..celula_l {
                    let alpha = glifo[(gy * celula_l + gx) as usize] as u32;
                    if alpha == 0 {
                        continue;
                    }
                    let misturar = |canal: u8| (canal as u32 * alpha / 255) as u8;
                    let px = x + gx as i32;
                    let py = topo + gy as i32;
                    if px >= 0 && py >= 0 {
                        tela.escrever(
                            px as u32,
                            py as u32,
                            Cor {
                                r: misturar(cor.r),
                                g: misturar(cor.g),
                                b: misturar(cor.b),
                            },
                        );
                    }
                }
            }
        }
        x += celula_l as i32;
    }
}
