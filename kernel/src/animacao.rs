//! A animação real da logo, continuada pelo kernel sem piscar.
//!
//! O bootloader acendeu a abertura e tocou os primeiros frames; o
//! kernel recebe no `BootInfo` em que frame a animação estava e onde a
//! logo está na tela. Aqui, decodificamos os frames em silêncio até
//! aquele ponto (sem desenhar) e seguimos desenhando do frame seguinte
//! — uma animação só, do ligar até o login, igual ao Windows.
//!
//! O formato é o mesmo do bootloader (scripts/gerar-assets.py): paleta
//! de 256 cores + delta XOR entre frames + RLE simples. Os assets são
//! os mesmos arquivos do bootloader, incluídos aqui por referência:
//! uma fonte só da arte, sem cópia que possa dessincronizar.

use crate::drivers::tela::Tela;
use comum::EstadoAnimacao;

/// Dimensões e durações dos assets, geradas por scripts/gerar-assets.py
/// (o mesmo arquivo que o bootloader inclui).
pub mod assets {
    // Nem toda constante é usada pelo kernel (as do modo detalhado do
    // bootloader, por exemplo): sem este allow, o compilador reclama.
    #![allow(dead_code)]
    include!("../../bootloader/assets/assets.rs");
}

/// Animação real da logo (60 frames do raio) em formato compacto
/// próprio, embutida no binário do kernel.
const ANIMACAO_BIN: &[u8] = include_bytes!("../../bootloader/assets/animacao.bin");

/// Textos fixos da abertura, os mesmos que o bootloader desenhou.
/// O kernel os redesenha ao voltar do modo detalhado, para a tela de
/// abertura ficar idêntica à do conceito.
pub const TITULO_ALPHA: &[u8] = include_bytes!("../../bootloader/assets/titulo.alpha");
pub const SUBTITULO_ALPHA: &[u8] = include_bytes!("../../bootloader/assets/subtitulo.alpha");
pub const DICA_ALPHA: &[u8] = include_bytes!("../../bootloader/assets/dica.alpha");

/// Buffer do frame atual já decodificado (índices de paleta, 1 byte por
/// pixel). Memória estática porque 480x480 = 230.400 bytes é grande
/// demais para a pilha com segurança.
///
/// SAFETY do `static mut`: o kernel desta entrega tem UMA linha de
/// execução (sem threads, sem interrupções mexendo aqui), então ninguém
/// acessa este buffer ao mesmo tempo que o loop da animação.
static mut FRAME_ATUAL: [u8; (assets::ANIMACAO.0 * assets::ANIMACAO.1) as usize] =
    [0; (assets::ANIMACAO.0 * assets::ANIMACAO.1) as usize];

/// A animação em andamento: onde estamos no arquivo e em que frame.
pub struct Animacao {
    /// Posição de leitura dentro de ANIMACAO_BIN (próximo frame).
    posicao: usize,
    /// Frame que será desenhado na próxima chamada a `desenhar_proximo`.
    pub frame: usize,
    /// Onde a logo está na tela (veio do BootInfo, não muda).
    pub estado: EstadoAnimacao,
}

impl Animacao {
    /// Retoma a animação do ponto exato em que o bootloader entregou.
    ///
    /// Como cada frame é delta contra o anterior, para chegar ao frame
    /// da entrega precisamos decodificar todos os anteriores — mas sem
    /// desenhar nenhum: a tela já mostra o frame certo, desenhado pelo
    /// bootloader. Decodificar em silêncio leva microssegundos e a
    /// transição fica invisível, sem tela preta e sem piscar.
    pub fn retomar(estado: EstadoAnimacao) -> Animacao {
        let mut animacao = Animacao {
            posicao: 256 * 3, // depois da paleta
            frame: 0,
            estado,
        };
        // Decodifica até (e incluindo) o frame que está na tela.
        let alvo = (estado.frame_atual as usize).min(assets::ANIMACAO_FRAMES - 1);
        loop {
            animacao.decodificar();
            if animacao.frame == alvo {
                break;
            }
            animacao.avancar();
        }
        animacao
    }

    /// Recomeça o ciclo do frame zero (buffer zerado, como no
    /// bootloader): o primeiro frame é delta contra tela preta.
    pub fn reiniciar_ciclo(&mut self) {
        // SAFETY: uma única linha de execução (ver FRAME_ATUAL).
        let frame = unsafe { &mut *core::ptr::addr_of_mut!(FRAME_ATUAL) };
        frame.fill(0);
        self.posicao = 256 * 3;
        self.frame = 0;
    }

    /// Avança o contador para o próximo frame, voltando ao zero no fim
    /// do ciclo de 60 frames.
    fn avancar(&mut self) {
        self.frame += 1;
        if self.frame >= assets::ANIMACAO_FRAMES {
            self.reiniciar_ciclo();
        }
    }

    /// Decodifica o frame atual por cima do anterior, no buffer
    /// estático, e deixa a posição pronta para o próximo.
    ///
    /// Formato de cada frame no arquivo: tamanho comprimido (u32) e o
    /// delta comprimido com RLE simples:
    ///   - byte 0x00 + contagem u16: N pixels iguais ao frame anterior;
    ///   - byte N (1..255): seguem N bytes literais de delta.
    /// Aplicar o delta é XOR byte a byte — o que não mudou tem delta
    /// zero e continua igual.
    fn decodificar(&mut self) {
        // SAFETY: uma única linha de execução (ver FRAME_ATUAL).
        let frame = unsafe { &mut *core::ptr::addr_of_mut!(FRAME_ATUAL) };
        let dados = ANIMACAO_BIN;
        let mut posicao = self.posicao;
        let tamanho = u32::from_le_bytes([
            dados[posicao],
            dados[posicao + 1],
            dados[posicao + 2],
            dados[posicao + 3],
        ]) as usize;
        posicao += 4;
        let fim = posicao + tamanho;
        let mut pixel = 0usize;
        while posicao < fim {
            let token = dados[posicao];
            posicao += 1;
            if token == 0 {
                // Sequência de zeros: pixels repetidos do frame anterior.
                let contagem =
                    u16::from_le_bytes([dados[posicao], dados[posicao + 1]]) as usize;
                posicao += 2;
                pixel += contagem;
            } else {
                // Literais: aplica o XOR de cada byte no pixel.
                for _ in 0..token {
                    frame[pixel] ^= dados[posicao];
                    pixel += 1;
                    posicao += 1;
                }
            }
        }
        self.posicao = fim;
    }

    /// Desenha o próximo frame da animação e devolve quanto tempo ele
    /// deve ficar na tela (a duração original do GIF, em ms).
    ///
    /// Na primeira chamada depois de `retomar`, desenha o frame
    /// SEGUINTE ao que o bootloader deixou na tela: continuidade
    /// perfeita, sem repetir nem pular frame.
    pub fn desenhar_proximo(&mut self, tela: &Tela) -> u32 {
        self.avancar();
        self.decodificar();
        let paleta = &ANIMACAO_BIN[..256 * 3];
        // SAFETY: uma única linha de execução (ver FRAME_ATUAL).
        let frame = unsafe { &*core::ptr::addr_of!(FRAME_ATUAL) };
        tela.frame_da_logo(
            paleta,
            frame,
            assets::ANIMACAO,
            self.estado.centro_x,
            self.estado.topo,
            self.estado.tamanho,
        );
        assets::ANIMACAO_DURACOES_MS[self.frame] as u32
    }
}
