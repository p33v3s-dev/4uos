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
//!
//! ---------------------------------------------------------------------
//! COMO LER ESTE CONTRATO (quem escreve, quem lê, o que quebra)
//! ---------------------------------------------------------------------
//! - Quem ESCREVE é o bootloader, uma única vez, numa página de memória
//!   reservada, logo antes de sair dos boot services e saltar.
//! - Quem LÊ é o kernel, logo no `_start`, recebendo o endereço desta
//!   estrutura no registrador rdi. Depois disso, o BootInfo continua
//!   sendo a fonte do kernel sobre a máquina (tela, memória, hora).
//! - Não há funções aqui de propósito: este arquivo é só o FORMATO da
//!   entrega. Comportamento mora em quem escreve e em quem lê.
//!
//! Por que só números e endereços, nada de objetos Rust?
//! Bootloader e kernel são binários separados: um `String` ou `Vec`
//! criado pelo bootloader apontaria para memória gerenciada por ele, e
//! o kernel não teria como interpretar (nem liberar) aquilo. Endereço
//! físico + quantidade é o vocabulário que os dois lados entendem sem
//! depender um do outro — o mesmo desenho dos contratos de boot do
//! mundo real (ex.: o BootInfo é o primo simples do que o Windows e o
//! Linux recebem dos seus carregadores).
//!
//! Por que endereços FÍSICOS funcionam aqui?
//! Porque ainda não há paginação: o kernel roda com o mapeamento que o
//! firmware deixou, onde endereço virtual e físico coincidem. Quando a
//! paginação entrar (entrega futura), este contrato ganha uma revisão:
//! ou os endereços passam a ser traduzidos, ou o kernel mapeia estas
//! regiões primeiro. É para mudanças assim que existe o campo `versao`.
//!
//! Regras para mexer neste contrato sem quebrar o boot:
//! 1. Mudou o layout (campo novo, removido ou reordenado)? Suba a
//!    `VERSAO`. Bootloader e kernel são compilados juntos pelo
//!    build-image.sh, mas a versão protege contra misturar um
//!    BOOTX64.EFI novo com um KERNEL.ELF velho na mesma partição.
//! 2. Campo novo entra no FIM da estrutura quando possível, e os
//!    `_reservado` existem para o alinhamento não mudar por acidente.
//! 3. Bandeiras são `u32`/`u8` com 0/1, nunca `bool` do Rust: o
//!    tamanho e os valores válidos de um bool são assunto do compilador,
//!    e do outro lado da entrega queremos bytes previsíveis.
//! 4. Todo campo novo precisa responder: quem preenche, quem lê, e o
//!    que acontece se vier zerado (o valor de "não consegui").

/// Estado da animação de abertura num dado instante.
///
/// É o que permite a animação ser UMA SÓ do ligar até o login: quem
/// estiver desenhando (bootloader primeiro, kernel depois) sabe em que
/// frame estamos e onde a logo está na tela, e continua dali sem apagar,
/// sem piscar e sem recomeçar do frame zero.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EstadoAnimacao {
///
/// Quem preenche: o bootloader, a cada frame desenhado, guardando o
/// estado mais recente; na entrega, vai a fotografia do último frame
/// que está na tela. Quem lê: o kernel, que continua do frame seguinte
/// no mesmo centro/topo/tamanho — é este trio de geometria que impede
/// a logo de pular de lugar na passagem. `centro_x` e `topo` são COM
/// sinal (i32) porque, numa tela menor que a logo, o canto pode ficar
/// fora da área visível (coordenada negativa), e o desenho recorta.
/// `Clone, Copy` porque é um pacotinho de números: copiar é barato e
/// evita empréstimo atravessando a entrega.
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
///
/// Quem preenche: o bootloader, traduzindo o mapa cru do firmware
/// antes de sair dos boot services. Quem lê: o kernel, para saber onde
/// pode pisar. O tamanho vem em PÁGINAS de 4 KiB (a unidade do UEFI),
/// não em bytes: para saber o tamanho em bytes, multiplique por 4096.
/// O `_reservado` completa o alinhamento de 8 bytes da estrutura, para
/// cada região do vetor começar num endereço alinhado e os dois lados
/// enxergarem os campos nos mesmos deslocamentos.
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

// O valor 7 não é por acaso: é o mesmo código que o UEFI usa para
// ConventionalMemory. Manter o número facilita conferir o mapa
// traduzido contra a especificação e contra o log do firmware.
/// RAM livre: o kernel pode usar.
pub const MEMORIA_LIVRE: u32 = 7;
/// Memória que o kernel deve preservar (dados de runtime do firmware,
/// memória mapeada de dispositivos etc.).
pub const MEMORIA_PRESERVAR: u32 = 0xffff_ffff;

// Este valor é inventado pelo 4UOS (todos os bits ligados) justamente
// para NÃO colidir com nenhum código do UEFI: ao ver 0xffffffff no
// mapa, o kernel sabe que foi o bootloader quem classificou a região
// como "não mexa", juntando vários tipos do firmware num só veredito.

/// Data e hora lidas do relógio do firmware (RTC) pelo bootloader,
/// antes de sair dos boot services. O kernel mostra no modo detalhado
/// e, nas próximas entregas, usa como ponto de partida do relógio do
/// sistema (o driver de RTC próprio vem na v0.4.0).
#[repr(C)]
///
/// Quem preenche: o bootloader, lendo o GetTime do firmware antes da
/// saída dos boot services. Quem lê: o kernel (modo detalhado, relógio
/// da área de trabalho). A bandeira `valida` separa "meia-noite de
/// verdade" de "não consegui ler": sem ela, uma falha de leitura
/// viraria silenciosamente 00:00:00 com cara de hora certa. O `Default`
/// derivado dá a estrutura toda zerada — que, com valida = 0, é
/// exatamente o valor de "não li".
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
///
/// Como o kernel usa cada grupo de campos, na ordem em que costuma ler:
/// 1. `assinatura` e `versao`: conferência de sanidade. Se a assinatura
///    não for "4UOS", o endereço recebido não é um BootInfo (bug de
///    entrega) e o kernel para com segurança em vez de desenhar lixo.
/// 2. Tela (`frame_buffer_base`, `largura`, `altura`, `passo`,
///    `formato_bgr`): reconstrói a mesma "Tela" do bootloader. Atenção
///    ao `passo`: é pixels por linha NA MEMÓRIA, que pode passar da
///    largura visível; desenhar com a largura no lugar entorta tudo.
/// 3. `animacao`: continua a abertura do frame seguinte, sem piscar.
/// 4. `mapa_memoria` + `mapa_memoria_len`: endereço e quantidade do
///    vetor de RegiaoMemoria. Vêm separados porque um vetor do Rust
///    (Vec) não atravessa a entrega — endereço + contagem, sim.
/// 5. `hora`: ponto de partida do relógio, se `valida` for 1.
/// O `_reservado` entre a contagem e a hora mantém o alinhamento
/// previsível dos campos seguintes nos dois binários.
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

// `from_le_bytes(*b"4UOS")` monta o número a partir das letras na ordem
// em que elas aparecem na memória (little-endian, como o x86 grava).
// Escrever o número em hexadecimal na mão convidaria a trocar a ordem
// das letras sem perceber; assim, quem lê o código vê "4UOS" e o
// compilador faz a conta. Suba a VERSAO a cada mudança de layout
// (ver as regras no cabeçalho deste arquivo).
