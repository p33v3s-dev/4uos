//! Contrato entre o bootloader e o kernel do 4UOS: o `BootInfo`.
//!
//! Por que uma crate separada? Bootloader e kernel são dois programas
//! compilados separados, com alvos diferentes (UEFI e bare-metal). Para
//! os dois concordarem sobre o que é entregue na passagem de controle,
//! os tipos da entrega moram aqui, num lugar só: se um lado mudar o
//! contrato, o outro para de compilar em vez de quebrar em silêncio na
//! hora do boot.
//!
//! Todos os tipos são `repr(C)`: o layout dos campos na memória é fixo e
//! igual nos dois programas, byte a byte. Nada de ponteiros para objetos
//! Rust (String, Vec...): só números e endereços físicos, que continuam
//! válidos depois que o bootloader sai dos boot services do firmware.
//!
//! O desenho segue o do Windows, como o criador pediu: o bootloader
//! acende a tela de abertura animada e o kernel MANTÉM a mesma animação
//! rodando enquanto inicializa, sem piscar, até o login. Para isso o
//! `BootInfo` carrega a tela já acesa (framebuffer) e o estado exato da
//! animação (frame atual e onde a logo está), e o kernel continua do
//! frame seguinte, na mesma posição.
#![no_std]

/// Estado da animação de abertura num dado instante.
///
/// É o que permite a animação ser UMA SÓ do ligar até o login: quem
/// estiver desenhando (bootloader primeiro, kernel depois) sabe em que
/// frame estamos e onde a logo está na tela, e continua dali sem apagar,
/// sem piscar e sem recomeçar do frame zero.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EstadoAnimacao {
    /// Frame atual da animação (0..59 na animação de 60 frames).
    pub frame_atual: u32,
    /// Centro horizontal da logo na tela, em pixels.
    pub centro_x: i32,
    /// Topo da logo na tela, em pixels.
    pub topo: i32,
    /// Lado do quadrado da logo na tela, em pixels.
    pub tamanho: u32,
}

/// Um pedaço da memória física, como o firmware descreveu no mapa de
/// memória do UEFI, já traduzido para o vocabulário do 4UOS.
///
/// O kernel precisa disto para saber onde pode pisar: quais regiões são
/// RAM livre para usar e quais estão ocupadas (firmware, framebuffer,
/// o próprio kernel...). Nas próximas entregas, o gerenciador de
/// memória do kernel nasce a partir desta lista.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegiaoMemoria {
    /// Endereço físico onde a região começa.
    pub inicio: u64,
    /// Tamanho da região em páginas de 4 KiB (a unidade do UEFI).
    pub paginas: u64,
    /// Tipo da região, no código do UEFI (ver constantes `MEMORIA_*`).
    pub tipo: u32,
    /// Preenchimento para o layout `repr(C)` ficar alinhado.
    pub _reservado: u32,
}

/// RAM livre: o kernel pode usar.
pub const MEMORIA_LIVRE: u32 = 7;
/// Memória que o kernel deve preservar (dados de runtime do firmware,
/// memória mapeada de dispositivos etc.).
pub const MEMORIA_PRESERVAR: u32 = 0xffff_ffff;

/// Data e hora lidas do relógio do firmware (RTC) pelo bootloader,
/// antes de sair dos boot services. O kernel mostra no modo detalhado
/// e, nas próximas entregas, usa como ponto de partida do relógio do
/// sistema (o driver de RTC próprio vem na v0.4.0).
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct HoraBoot {
    pub ano: u16,
    pub mes: u8,
    pub dia: u8,
    pub hora: u8,
    pub minuto: u8,
    pub segundo: u8,
    /// 1 se o bootloader conseguiu ler o relógio; 0 se não.
    pub valida: u8,
}

/// O que o bootloader entrega ao kernel quando ele assume.
///
/// O bootloader monta esta estrutura numa página de memória reservada,
/// sai dos boot services e salta para o kernel passando o endereço dela.
/// Daí em diante, é a única fonte do kernel sobre a máquina: tela,
/// animação, memória e hora — o firmware não ajuda mais.
#[repr(C)]
pub struct BootInfo {
    /// Assinatura para o kernel conferir que recebeu o contrato certo
    /// ("4UOS" em ASCII). Se não bater, o kernel para com segurança.
    pub assinatura: u32,
    /// Versão do contrato. Sobe quando o layout mudar.
    pub versao: u32,
    /// Endereço físico do framebuffer GOP (a tela já acesa).
    pub frame_buffer_base: u64,
    /// Largura visível da tela, em pixels.
    pub largura: u32,
    /// Altura visível da tela, em pixels.
    pub altura: u32,
    /// Pixels por linha na memória (passo/scanline).
    pub passo: u32,
    /// 0 = RGB, 1 = BGR (ordem dos bytes de cada pixel).
    pub formato_bgr: u32,
    /// Estado da animação no momento da entrega.
    pub animacao: EstadoAnimacao,
    /// Endereço físico do vetor de `RegiaoMemoria` (mapa de memória).
    pub mapa_memoria: u64,
    /// Quantas regiões o mapa tem.
    pub mapa_memoria_len: u32,
    /// Preenchimento para alinhar o campo seguinte.
    pub _reservado: u32,
    /// Data/hora do RTC no momento do boot.
    pub hora: HoraBoot,
}

/// Assinatura do `BootInfo`: os bytes ASCII de "4UOS".
pub const ASSINATURA: u32 = u32::from_le_bytes(*b"4UOS");
/// Versão atual do contrato BootInfo.
pub const VERSAO: u32 = 1;
