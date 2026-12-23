//! Bootloader UEFI do 4UOS — a primeira coisa que roda quando o
//! computador liga, antes de existir sistema operacional.
//!
//! O que é um bootloader? É o programa que o firmware (UEFI, o substituto
//! moderno da BIOS) carrega do disco e executa primeiro. O trabalho dele,
//! nas entregas futuras, é preparar a máquina e entregar o controle ao
//! kernel. Nesta entrega (v0.1.0 "Acorda" + visual), ele ainda não carrega
//! kernel: acende a tela de abertura idêntica ao conceito aprovado, com a
//! animação REAL da logo em loop, e fica nela.
//!
//! Como ele funciona, passo a passo:
//! 1. O firmware UEFI carrega este programa e chama `efi_main`.
//! 2. Pedimos ao firmware o protocolo GOP (Graphics Output Protocol),
//!    que é a "tela" oficial do UEFI: um framebuffer (memória de pixels).
//! 3. Desenhamos a tela inicial idêntica ao conceito aprovado: fundo preto,
//!    a logo real do P33V3S grande no centro e o nome em fonte suave.
//!    Animação e textos são assets pré-renderizados
//!    (scripts/gerar-assets.py) embutidos no binário; aqui só decodificamos
//!    e misturamos os pixels na tela.
//! 4. Tocamos os 60 frames da animação real do raio em loop, no ritmo
//!    original (ciclo de 5 s), redesenhando só a região da logo. Sem
//!    círculo girando, como o conceito.
//! 5. Enquanto anima, lemos o teclado pelo Simple Text Input do UEFI:
//!    apertar **Esc** alterna para o modo detalhado (mensagens reais do
//!    boot, como no Linux) e Esc de novo volta para a abertura. Esc foi
//!    escolhido pelo criador porque Ctrl+Alt+Del reinicia a máquina ou
//!    entra na BIOS — não serve para só olhar os detalhes.
//!
//! Igual ao Windows: lá, o bootloader acende a tela de abertura e o
//! kernel MANTÉM a mesma animação rodando enquanto inicializa, sem
//! piscar, até o login. Aqui o desenho é o mesmo: o bootloader acende a
//! animação e, na v0.2.0, entrega ao kernel o `BootInfo` (framebuffer +
//! estado da animação: frame atual e onde a logo está na tela). O kernel
//! continua do frame seguinte, na mesma posição — uma animação só, do
//! ligar até entrar. O tipo `BootInfo` já está definido abaixo para
//! deixar essa interface pronta e documentada.
//!
//! Regra do projeto: `unsafe` mínimo, justificado e comentado. Aqui ele
//! existe só onde o UEFI exige: ler as tabelas do firmware, chamar as
//! funções dele e escrever nos pixels do framebuffer. Todo o desenho
//! acima disso é Rust seguro, e cada bloco `unsafe` explica o porquê.
//!
//! Padrão do projeto: o código se documenta. Cada função diz o que faz e
//! por quê, para o criador aprender lendo o próprio código-fonte.
#![no_std]
#![no_main]

use core::ffi::c_void;
use core::panic::PanicInfo;

// ---------------------------------------------------------------------------
// Tipos mínimos do UEFI (só o que esta entrega usa)
// ---------------------------------------------------------------------------

type Status = usize;
type Handle = *mut c_void;
const STATUS_SUCCESS: Status = 0;

/// GUID do protocolo GOP, definido pela especificação UEFI.
#[repr(C)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

const GOP_GUID: Guid = Guid {
    data1: 0x9042_a9de,
    data2: 0x23dc,
    data3: 0x4a38,
    data4: [0x96, 0xfb, 0x7a, 0xde, 0xd0, 0x80, 0x51, 0x6a],
};

/// Tabela de serviços de boot: só declaramos os ponteiros até os que usamos.
/// Os campos `_` existem para os deslocamentos (offsets) baterem com a
/// especificação UEFI; não os chamamos nesta entrega.
#[repr(C)]
struct BootServices {
    _cabecalho: [u8; 24],
    _raise_tpl: usize,
    _restore_tpl: usize,
    _allocate_pages: usize,
    _free_pages: usize,
    _get_memory_map: usize,
    _allocate_pool: usize,
    _free_pool: usize,
    _create_event: usize,
    _set_timer: usize,
    _wait_for_event: usize,
    _signal_event: usize,
    _close_event: usize,
    _check_event: usize,
    _install_protocol_interface: usize,
    _reinstall_protocol_interface: usize,
    _uninstall_protocol_interface: usize,
    _handle_protocol: usize,
    _reservado: usize,
    _register_protocol_notify: usize,
    _locate_handle: usize,
    _locate_device_path: usize,
    _install_configuration_table: usize,
    _load_image: usize,
    _start_image: usize,
    _exit: usize,
    _unload_image: usize,
    _exit_boot_services: usize,
    _get_next_monotonic_count: usize,
    /// Espera N microssegundos (usado no ritmo dos frames da animação).
    stall: unsafe extern "efiapi" fn(usize) -> Status,
    /// Desliga o watchdog para a tela inicial não ser resetada pelo firmware.
    set_watchdog_timer: unsafe extern "efiapi" fn(u64, u64, usize, *const u16) -> Status,
    _connect_controller: usize,
    _disconnect_controller: usize,
    _open_protocol: usize,
    _close_protocol: usize,
    _open_protocol_information: usize,
    _protocols_per_handle: usize,
    _locate_handle_buffer: usize,
    /// Encontra um protocolo pelo GUID. É assim que pedimos a tela (GOP).
    locate_protocol: unsafe extern "efiapi" fn(*const Guid, *mut c_void, *mut *mut c_void) -> Status,
}

/// Tabela do sistema: o firmware entrega isto para o nosso programa.
#[repr(C)]
struct SystemTable {
    _cabecalho: [u8; 24],
    _firmware_vendor: *const u16,
    _firmware_revision: u32,
    _pad: u32,
    _console_in_handle: Handle,
    /// Teclado do firmware (Simple Text Input): é daqui que lemos o Esc.
    con_in: *const SimpleTextInput,
    _console_out_handle: Handle,
    _con_out: *mut c_void,
    _standard_error_handle: Handle,
    _std_err: *mut c_void,
    _runtime_services: *mut c_void,
    boot_services: *const BootServices,
}

/// Informações do modo de vídeo atual do GOP.
#[repr(C)]
struct GopModeInfo {
    _version: u32,
    horizontal: u32,
    vertical: u32,
    /// 0 = RGB, 1 = BGR (ordem dos bytes de cada pixel).
    pixel_format: u32,
    _pixel_information: [u32; 4],
    pixels_per_scan_line: u32,
}

/// Modo atual do GOP: onde fica o framebuffer e qual o tamanho dele.
#[repr(C)]
struct GopMode {
    _max_mode: u32,
    _mode: u32,
    info: *const GopModeInfo,
    _size_of_info: usize,
    frame_buffer_base: u64,
    _frame_buffer_size: usize,
}

/// Uma tecla lida do firmware: código de varredura + caractere.
/// Teclas especiais (Esc, setas, F1...) vêm no `scan_code`; letras e
/// números vêm no `unicode_char`.
#[repr(C)]
#[derive(Default)]
struct InputKey {
    scan_code: u16,
    unicode_char: u16,
}

/// Código de varredura do Esc na especificação UEFI (SCAN_ESC).
const SCAN_ESC: u16 = 0x17;

/// Protocolo Simple Text Input: o teclado oficial do UEFI.
/// Só declaramos as funções que usamos; os deslocamentos seguem a
/// especificação (Reset, ReadKeyStroke, WaitForKey).
#[repr(C)]
struct SimpleTextInput {
    _reset: usize,
    /// Lê uma tecla se houver; devolve erro "não pronto" se não houver.
    read_key_stroke: unsafe extern "efiapi" fn(*const SimpleTextInput, *mut InputKey) -> Status,
    _wait_for_key: usize,
}

/// O protocolo GOP em si: três funções e o modo atual.
#[repr(C)]
struct GraphicsOutput {
    _query_mode: usize,
    _set_mode: usize,
    _blt: usize,
    mode: *const GopMode,
}

// ---------------------------------------------------------------------------
// Assets embutidos (gerados por scripts/gerar-assets.py)
// ---------------------------------------------------------------------------

mod assets {
    include!("../assets/assets.rs");
}

/// Animação real da logo (60 frames do raio) em formato compacto próprio:
/// paleta de 256 cores + delta XOR entre frames + RLE simples, gerado por
/// scripts/gerar-assets.py. `include_bytes!` cola o arquivo dentro do
/// binário na compilação: sem sistema de arquivos nem decodificador de
/// GIF/PNG no boot — só o decodificador pequeno mais abaixo.
/// Máscaras de transparência dos textos (anti-aliasing da fonte TTF).
const TITULO_ALPHA: &[u8] = include_bytes!("../assets/titulo.alpha");
const SUBTITULO_ALPHA: &[u8] = include_bytes!("../assets/subtitulo.alpha");
const DICA_ALPHA: &[u8] = include_bytes!("../assets/dica.alpha");
/// Máscaras das linhas do modo detalhado (Esc), na ordem em que aparecem.
const DETALHE_TITULO_ALPHA: &[u8] = include_bytes!("../assets/detalhe-titulo.alpha");
const DETALHE_LINHAS: [(&[u8], (u32, u32)); 7] = [
    (include_bytes!("../assets/detalhe-1.alpha"), assets::DETALHE_1),
    (include_bytes!("../assets/detalhe-2.alpha"), assets::DETALHE_2),
    (include_bytes!("../assets/detalhe-3.alpha"), assets::DETALHE_3),
    (include_bytes!("../assets/detalhe-4.alpha"), assets::DETALHE_4),
    (include_bytes!("../assets/detalhe-5.alpha"), assets::DETALHE_5),
    (include_bytes!("../assets/detalhe-6.alpha"), assets::DETALHE_6),
    (include_bytes!("../assets/detalhe-7.alpha"), assets::DETALHE_7),
];
const ANIMACAO_BIN: &[u8] = include_bytes!("../assets/animacao.bin");

// ---------------------------------------------------------------------------
// Continuidade bootloader -> kernel (igual ao Windows)
// ---------------------------------------------------------------------------

/// Estado da animação de abertura num dado instante.
///
/// É o que permite a animação ser UMA SÓ do ligar até o login: quem
/// estiver desenhando (bootloader agora, kernel na v0.2.0) sabe em que
/// frame estamos e onde a logo está na tela, e continua dali sem apagar,
/// sem piscar e sem recomeçar do frame zero.
#[derive(Clone, Copy)]
struct EstadoAnimacao {
    /// Frame atual da animação (0..ANIMACAO_FRAMES-1).
    frame_atual: usize,
    /// Centro horizontal da logo na tela, em pixels.
    centro_x: i32,
    /// Topo da logo na tela, em pixels.
    topo: i32,
    /// Lado do quadrado da logo na tela, em pixels.
    tamanho: u32,
}

/// O que o bootloader entrega ao kernel quando ele assumir (v0.2.0).
///
/// `repr(C)` fixa o layout dos campos na memória, para bootloader e
/// kernel — compilados separados — concordarem byte a byte. Além do
/// framebuffer (a tela já acesa, do jeito que está), vai o estado da
/// animação: o kernel redesenha o próximo frame por cima, na mesma
/// posição, e a abertura continua sem piscar, igual ao Windows.
#[repr(C)]
struct BootInfo {
    /// Endereço físico do framebuffer GOP.
    frame_buffer_base: u64,
    /// Largura visível da tela, em pixels.
    largura: u32,
    /// Altura visível da tela, em pixels.
    altura: u32,
    /// Pixels por linha na memória (passo/scanline).
    passo: u32,
    /// 0 = RGB, 1 = BGR (ordem dos bytes de cada pixel).
    formato_bgr: u32,
    /// Estado da animação no momento da entrega.
    animacao: EstadoAnimacao,
}

// ---------------------------------------------------------------------------
// Tela: desenho seguro por cima do framebuffer
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Cor {
    r: u8,
    g: u8,
    b: u8,
}

const PRETO: Cor = Cor { r: 0, g: 0, b: 0 };
const BRANCO: Cor = Cor { r: 0xf7, g: 0xf4, b: 0xff };
const LILAS: Cor = Cor { r: 0xc9, g: 0xb8, b: 0xe8 };
const ROXO_SUAVE: Cor = Cor { r: 0x9d, g: 0x8c, b: 0xc7 };

struct Tela {
    base: *mut u32,
    largura: u32,
    altura: u32,
    /// Pixels por linha na memória (pode ser maior que a largura visível).
    passo: u32,
    formato_bgr: bool,
}

impl Tela {
    /// Escreve um único pixel na tela, na posição (x, y).
    /// É a única porta de saída gráfica do bootloader: tudo que aparece
    /// na tela passa por aqui, pixel a pixel, direto na memória de vídeo.
    fn escrever(&self, x: u32, y: u32, cor: Cor) {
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
        // framebuffer que o firmware entregou via GOP, 4 bytes por pixel.
        unsafe {
            core::ptr::write_volatile(self.base.add(indice), valor);
        }
    }

    /// Pinta a tela inteira de uma cor só (o fundo preto do conceito).
    fn preencher(&self, cor: Cor) {
        for y in 0..self.altura {
            for x in 0..self.largura {
                self.escrever(x, y, cor);
            }
        }
    }

    /// Desenha um frame da animação da logo, escalado para `destino` px,
    /// com amostragem bilinear (suave, sem serrilhado).
    ///
    /// `indices` é o frame já decodificado: 1 byte por pixel, apontando
    /// para uma cor da `paleta` (256 cores RGB). Bilinear mistura as
    /// CORES dos 4 pixels vizinhos — nunca os índices, que são só
    /// etiquetas sem significado numérico.
    fn frame_da_logo(
        &self,
        paleta: &[u8],
        indices: &[u8],
        centro_x: i32,
        topo: i32,
        destino: u32,
    ) {
        let (origem_l, origem_a) = assets::ANIMACAO;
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

    /// Desenha um texto a partir da máscara alpha pré-renderizada, com a
    /// cor misturada sobre o fundo preto — bordas suaves, nada quadrado.
    fn texto(&self, mascara: &[u8], dimensoes: (u32, u32), centro_x: i32, topo: i32, cor: Cor) {
        let inicio_x = centro_x - dimensoes.0 as i32 / 2;
        self.texto_em(mascara, dimensoes, inicio_x, topo, cor);
    }

    /// Mesmo desenho de texto, mas com o canto esquerdo em `inicio_x`
    /// (o modo detalhado alinha as mensagens à esquerda, como um log).
    fn texto_em(&self, mascara: &[u8], dimensoes: (u32, u32), inicio_x: i32, topo: i32, cor: Cor) {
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

/// Monta a parte FIXA da tela de abertura: fundo, nome, subtítulo e dica.
/// Layout idêntico ao conceito aprovado: fundo preto, logo grande
/// centralizada (desenhada frame a frame pelo loop da animação), nome
/// branco abaixo, subtítulo lilás e dica no rodapé. Sem círculo girando.
/// Devolve o estado inicial da animação (onde a logo fica na tela).
fn desenhar_tela_inicial(tela: &Tela) -> EstadoAnimacao {
    let centro_x = tela.largura as i32 / 2;
    // Logo proporcional à altura da tela (no conceito, ~60% da altura).
    let logo_tamanho = (tela.altura * 60 / 100).min(tela.largura * 75 / 100);
    let logo_topo = tela.altura as i32 * 8 / 100;

    tela.preencher(PRETO);

    let nome_topo = logo_topo + logo_tamanho as i32 + tela.altura as i32 * 3 / 100;
    tela.texto(TITULO_ALPHA, assets::TITULO, centro_x, nome_topo, BRANCO);
    tela.texto(
        SUBTITULO_ALPHA,
        assets::SUBTITULO,
        centro_x,
        nome_topo + assets::TITULO.1 as i32 + 18,
        LILAS,
    );
    tela.texto(
        DICA_ALPHA,
        assets::DICA,
        centro_x,
        tela.altura as i32 - assets::DICA.1 as i32 - 36,
        ROXO_SUAVE,
    );

    EstadoAnimacao {
        frame_atual: 0,
        centro_x,
        topo: logo_topo,
        tamanho: logo_tamanho,
    }
}

/// Desenha o modo detalhado: fundo preto, título e as mensagens reais
/// do boot alinhadas à esquerda, como o log do Linux. É a vista que o
/// Esc revela durante a abertura (RF-03); Esc de novo volta.
fn desenhar_detalhado(tela: &Tela) {
    tela.preencher(PRETO);
    let margem_x = tela.largura as i32 * 8 / 100;
    let mut y = tela.altura as i32 * 10 / 100;
    tela.texto_em(DETALHE_TITULO_ALPHA, assets::DETALHE_TITULO, margem_x, y, BRANCO);
    y += assets::DETALHE_TITULO.1 as i32 + 36;
    for (i, (mascara, dimensoes)) in DETALHE_LINHAS.iter().enumerate() {
        // Última linha é a dica de voltar: lilás, separada das mensagens.
        let (cor, espaco) = if i == DETALHE_LINHAS.len() - 1 {
            y += 18;
            (LILAS, 0)
        } else {
            (BRANCO, 14)
        };
        tela.texto_em(mascara, *dimensoes, margem_x, y, cor);
        y += dimensoes.1 as i32 + espaco;
    }
}

/// Pergunta ao firmware se o Esc foi apertado desde a última leitura.
///
/// Lê teclas até a fila esvaziar (descartando as outras: nesta entrega
/// só o Esc importa) e devolve `true` se algum Esc apareceu. Sem tecla,
/// o firmware responde "não pronto" e devolvemos `false` na hora —
/// nunca travamos esperando, porque a animação precisa continuar.
fn esc_pressionado(con_in: *const SimpleTextInput) -> bool {
    if con_in.is_null() {
        return false;
    }
    let mut achou_esc = false;
    loop {
        let mut tecla = InputKey::default();
        // SAFETY: con_in veio da tabela do sistema do firmware e
        // `tecla` é um buffer válido para ele escrever a tecla lida.
        let status = unsafe { ((*con_in).read_key_stroke)(con_in, &mut tecla) };
        if status != STATUS_SUCCESS {
            break; // fila vazia (ou erro): nada mais para ler agora
        }
        if tecla.scan_code == SCAN_ESC {
            achou_esc = true;
        }
    }
    achou_esc
}

/// Espera `ms` milissegundos vigiando o teclado em fatias de 5 ms.
/// Devolve `true` se o Esc foi apertado durante a espera — é assim que
/// a abertura responde ao Esc sem parar a animação para esperar tecla.
fn esperar_com_esc(boot: &BootServices, con_in: *const SimpleTextInput, ms: u32) -> bool {
    let mut restante = ms;
    while restante > 0 {
        if esc_pressionado(con_in) {
            return true;
        }
        let fatia = restante.min(5);
        // SAFETY: Stall é a espera oficial do firmware (microssegundos).
        unsafe {
            (boot.stall)(fatia as usize * 1000);
        }
        restante -= fatia;
    }
    esc_pressionado(con_in)
}

/// Fica no modo detalhado até o Esc ser apertado de novo.
/// Antes, espera 300 ms drenando a fila: sem isso, o mesmo aperto que
/// abriu o modo detalhado (ou a repetição ao segurar a tecla) fecharia
/// a tela na mesma hora.
fn aguardar_esc_para_voltar(boot: &BootServices, con_in: *const SimpleTextInput) {
    let _ = esperar_com_esc(boot, con_in, 300);
    while !esperar_com_esc(boot, con_in, 50) {}
    let _ = esperar_com_esc(boot, con_in, 300);
}

/// Buffer do frame atual já decodificado (índices de paleta, 1 byte por
/// pixel). Fica em memória estática porque 480x480 = 230.400 bytes é
/// grande demais para a pilha do bootloader com segurança.
///
/// SAFETY do `static mut`: no boot só existe UMA linha de execução (sem
/// threads, sem interrupções nossas mexendo aqui), então ninguém acessa
/// este buffer ao mesmo tempo que o loop da animação.
static mut FRAME_ATUAL: [u8; (assets::ANIMACAO.0 * assets::ANIMACAO.1) as usize] =
    [0; (assets::ANIMACAO.0 * assets::ANIMACAO.1) as usize];

/// Decodifica o próximo frame da animação por cima do frame anterior.
///
/// O formato (scripts/gerar-assets.py) guarda cada frame como DELTA
/// (XOR) contra o anterior, comprimido com um RLE simples:
///   - byte 0x00 + contagem u16: N pixels iguais ao frame anterior;
///   - byte N (1..255): seguem N bytes literais de delta.
/// Aplicar o delta é XOR byte a byte no buffer do frame atual — o que
/// não mudou tem delta zero e continua igual. Devolve a posição no
/// arquivo logo depois deste frame, para o próximo ser lido em sequência.
/// O primeiro frame é delta contra o buffer zerado (tela preta).
fn decodificar_proximo_frame(dados: &[u8], mut posicao: usize, frame: &mut [u8]) -> usize {
    // Cada frame no arquivo começa com o tamanho comprimido (u32).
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
            // Literais: aplica o XOR de cada byte no pixel correspondente.
            for _ in 0..token {
                frame[pixel] ^= dados[posicao];
                pixel += 1;
                posicao += 1;
            }
        }
    }
    fim
}

/// Dorme o processador para sempre, sem gastar energia nem travar o firmware.
fn parar() -> ! {
    loop {
        // SAFETY: `hlt` só pausa o processador até a próxima interrupção;
        // o loop garante que nunca retornamos ao firmware sem querer.
        unsafe {
            core::arch::asm!("hlt", options(nomem, nostack));
        }
    }
}

/// Ponto de entrada que o firmware UEFI chama.
#[no_mangle]
extern "efiapi" fn efi_main(_imagem: Handle, sistema: *const SystemTable) -> Status {
    // SAFETY: o firmware garante que `sistema` aponta para a tabela do
    // sistema UEFI válida durante toda a execução do nosso programa.
    let boot = unsafe { &*(*sistema).boot_services };
    // SAFETY: idem — o teclado do firmware fica na tabela do sistema.
    let con_in = unsafe { (*sistema).con_in };

    // Desliga o watchdog: sem isso, o firmware resetaria a máquina em
    // alguns minutos achando que travamos.
    // SAFETY: função do firmware com os argumentos da especificação;
    // tempo zero desliga o watchdog.
    unsafe {
        (boot.set_watchdog_timer)(0, 0, 0, core::ptr::null());
    }

    // Pede ao firmware o protocolo da tela (GOP).
    let mut gop_bruto: *mut c_void = core::ptr::null_mut();
    // SAFETY: passamos o GUID oficial do GOP e um ponteiro válido para
    // receber o protocolo; o firmware escreve nele se encontrar a tela.
    let status = unsafe {
        (boot.locate_protocol)(&GOP_GUID, core::ptr::null_mut(), &mut gop_bruto)
    };
    if status != STATUS_SUCCESS || gop_bruto.is_null() {
        parar();
    }

    // SAFETY: o firmware entregou um GOP válido; lemos o modo atual e as
    // informações de vídeo que ele mantém enquanto estamos no boot.
    let tela = unsafe {
        let gop = &*(gop_bruto as *const GraphicsOutput);
        let modo = &*gop.mode;
        let info = &*modo.info;
        Tela {
            base: modo.frame_buffer_base as *mut u32,
            largura: info.horizontal,
            altura: info.vertical,
            passo: info.pixels_per_scan_line,
            formato_bgr: info.pixel_format == 1,
        }
    };

    // Desenha a parte fixa da tela de abertura uma vez (fundo e textos);
    // a logo é desenhada frame a frame, em loop, logo abaixo.
    let mut estado = desenhar_tela_inicial(&tela);

    // O BootInfo já nasce montado com a tela e o estado da animação:
    // nesta entrega ele ainda não é entregue a ninguém (não há kernel),
    // mas a interface está pronta — na v0.2.0, em vez de tocar a
    // animação para sempre aqui, o bootloader carrega o kernel, entrega
    // este BootInfo e o kernel continua do frame seguinte, sem piscar,
    // igual ao Windows.
    let _boot_info = BootInfo {
        frame_buffer_base: tela.base as u64,
        largura: tela.largura,
        altura: tela.altura,
        passo: tela.passo,
        formato_bgr: tela.formato_bgr as u32,
        animacao: estado,
    };

    // Toca a animação real da logo em loop, no ritmo original do GIF
    // (80/90 ms por frame, ciclo de 5 s). Só a região da logo é
    // redesenhada; os textos ficam parados. A luz passa contínua por
    // todo o rabo, incluindo a ponta, sem círculo girando.
    //
    // Layout de ANIMACAO_BIN: paleta (256 cores x 3 bytes) e, por frame,
    // tamanho u32 + delta comprimido, em sequência.
    let paleta = &ANIMACAO_BIN[..256 * 3];
    // SAFETY: uma única linha de execução no boot (ver FRAME_ATUAL).
    let frame = unsafe { &mut *core::ptr::addr_of_mut!(FRAME_ATUAL) };
    loop {
        // Recomeço do ciclo: o primeiro frame é delta contra tela preta,
        // então zeramos o buffer antes de decodificá-lo de novo.
        frame.fill(0);
        let mut posicao = 256 * 3;
        for indice in 0..assets::ANIMACAO_FRAMES {
            estado.frame_atual = indice;
            posicao = decodificar_proximo_frame(ANIMACAO_BIN, posicao, frame);
            tela.frame_da_logo(paleta, frame, estado.centro_x, estado.topo, estado.tamanho);
            // Espera a duração original deste frame vigiando o Esc:
            // apertou, alterna para o modo detalhado (RF-03); Esc de
            // novo volta e a abertura recomeça o ciclo da animação.
            if esperar_com_esc(boot, con_in, assets::ANIMACAO_DURACOES_MS[indice] as u32) {
                desenhar_detalhado(&tela);
                aguardar_esc_para_voltar(boot, con_in);
                estado = desenhar_tela_inicial(&tela);
                break;
            }
        }
    }
}

#[panic_handler]
fn panico(_info: &PanicInfo) -> ! {
    parar();
}
