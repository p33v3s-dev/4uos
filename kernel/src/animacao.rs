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

//!
//! Quem chama: só o `main.rs` — `retomar` uma vez na chegada e
//! `desenhar_proximo` a cada frame da abertura. Entrega: frames da logo
//! desenhados no quadro reserva e a duração de cada um. NÃO faz: não
//! decide quando a abertura termina nem trata teclas (isso é do laço
//! principal); também não lê arquivo nenhum — a animação já vem
//! embutida no binário (`include_bytes!`), porque ainda não há sistema
//! de arquivos para abrir nada em tempo de execução.
use crate::drivers::tela::Tela;
use comum::EstadoAnimacao;

/// Dimensões e durações dos assets, geradas por scripts/gerar-assets.py
/// (o mesmo arquivo que o bootloader inclui).
/// Constantes geradas (dimensões, durações, textos) compartilhadas com
/// o bootloader por inclusão do mesmo arquivo: uma fonte só da verdade.
/// Se cada um tivesse sua cópia, bastaria regenerar um lado para a
/// logo mudar de tamanho no meio da transição e piscar.
pub mod assets {
    // Nem toda constante é usada pelo kernel (as do modo detalhado do
    // bootloader, por exemplo): sem este allow, o compilador reclama.
    #![allow(dead_code)]
    include!("../../bootloader/assets/assets.rs");
}

/// Animação real da logo (60 frames do raio) em formato compacto
/// próprio, embutida no binário do kernel.
/// Os bytes da animação embutidos no binário do kernel.
/// Formato: paleta de 256 cores (768 bytes) e depois os 60 frames
/// comprimidos. Embutir é o que permite animar antes de existir disco,
/// sistema de arquivos ou alocador.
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
/// Buffer do frame atual já decodificado (índices de paleta).
///
/// Por que estático e não variável local: 480×480 = 230.400 bytes numa
/// pilha de 64 KiB estouraria a pilha na primeira chamada. Memória
/// estática mora no próprio binário carregado, sem custo de pilha.
/// `static mut` exige `unsafe` a cada acesso porque o Rust não pode
/// provar sozinho que ninguém acessa ao mesmo tempo; aqui a garantia
/// é nossa: uma única linha de execução, sem interrupções desenhando.
static mut FRAME_ATUAL: [u8; (assets::ANIMACAO.0 * assets::ANIMACAO.1) as usize] =
    [0; (assets::ANIMACAO.0 * assets::ANIMACAO.1) as usize];

/// A animação em andamento: onde estamos no arquivo e em que frame.
/// A animação em andamento: posição no arquivo, frame e geometria.
///
/// Invariante que o resto do código presume: `posicao` aponta sempre
/// para o começo do PRÓXIMO frame a decodificar, e o buffer estático
/// guarda o frame `frame` já decodificado. Quebrar essa dupla faz a
/// animação pular, repetir ou mostrar lixo.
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
    /// Retoma a animação do ponto exato em que o bootloader entregou.
    ///
    /// Entrada: estado vindo no `BootInfo` (frame atual e geometria).
    /// Saída: animação pronta para desenhar o frame SEGUINTE.
    /// Efeito: nenhum na tela — e esse é o ponto.
    ///
    /// Passo a passo de retomar sem piscar:
    /// 1. Cada frame é guardado como diferença (delta XOR) contra o
    ///    anterior; não existe "pular direto" para o frame 37 sem
    ///    aplicar os deltas 0..37 em ordem. Pular daria imagem errada.
    /// 2. Então decodificamos um a um, em silêncio, sem desenhar: a
    ///    tela já mostra o frame certo, desenhado pelo bootloader.
    ///    Desenhar aqui repetiria frames e a abertura "voltaria".
    /// 3. Paramos exatamente no frame que está na tela, com `posicao`
    ///    apontando para o próximo. A próxima chamada a
    ///    `desenhar_proximo` avança e desenha o seguinte: continuidade
    ///    perfeita, sem repetir nem pular, sem tela preta no meio.
    /// O limite `.min(frames - 1)` protege contra um estado impossível
    /// vindo do contrato: melhor retomar do último frame do que ler
    /// além do fim do arquivo embutido.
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
    /// Recomeça o ciclo do frame zero.
    ///
    /// Zerar o buffer é obrigatório: o primeiro frame é delta contra
    /// tela preta (índice 0). Sem zerar, o XOR misturaria o fim do
    /// ciclo anterior com o começo do novo e a logo sairia borrada.
    pub fn reiniciar_ciclo(&mut self) {
        // SAFETY: uma única linha de execução (ver FRAME_ATUAL).
        let frame = unsafe { &mut *core::ptr::addr_of_mut!(FRAME_ATUAL) };
        frame.fill(0);
        self.posicao = 256 * 3;
        self.frame = 0;
    }

    /// Avança o contador para o próximo frame, voltando ao zero no fim
    /// do ciclo de 60 frames.
    /// Avança o contador de frame, voltando a zero no fim do ciclo.
    /// Efeito colateral ao virar o ciclo: `reiniciar_ciclo` zera o
    /// buffer e volta a posição de leitura para depois da paleta.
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
    /// Decodifica o frame atual por cima do anterior, no buffer.
    ///
    /// Passo a passo do formato (cada comando explicado):
    /// 1. Ler 4 bytes como tamanho comprimido deste frame (little-
    ///    endian, a ordem natural do x86): sem saber onde o frame
    ///    termina, não saberíamos onde o próximo começa.
    /// 2. Percorrer os tokens até esse fim: token 0 significa "os
    ///    próximos 2 bytes são uma contagem de pixels que NÃO mudaram"
    ///    — apenas avançamos o cursor de pixel, sem tocar no buffer.
    ///    É isso que comprime bem: a maior parte da logo não muda
    ///    entre frames vizinhos.
    /// 3. Token N (1..255): seguem N bytes literais de delta; cada um
    ///    é aplicado com XOR no pixel correspondente. XOR é a escolha
    ///    esperta: delta zero mantém o pixel, e aplicar o mesmo delta
    ///    de novo desfaz — o codificador só guarda "o que mudou".
    /// 4. Ao sair, `posicao` fica no começo do próximo frame,
    ///    mantendo a invariante descrita na struct.
    /// Não há checagem de limites aqui de propósito: o arquivo é
    /// gerado pelo nosso script e embutido; se ele estivesse
    /// corrompido, o erro apareceria igual no bootloader.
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
    /// Desenha o próximo frame e devolve sua duração em ms.
    ///
    /// Passo a passo: avançar o contador (com virada de ciclo se
    /// preciso), decodificar esse frame sobre o buffer, e entregar
    /// paleta + índices + geometria para a tela ampliar com suavidade
    /// (`frame_da_logo`). A duração devolvida é a original do GIF:
    /// quem chama espera esse tempo com o frame na tela — é o que
    /// mantém o ritmo do raio igual ao conceito, nem rápido nem lento.
    /// Efeito: só o quadro reserva muda; apresentar é do chamador.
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
