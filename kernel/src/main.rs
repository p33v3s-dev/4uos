//! Kernel do 4UOS — o coração do sistema operacional.
//!
//! O que é o kernel? É o programa que assume a máquina depois do
//! bootloader e nunca mais devolve: gerencia memória, teclado, tela e,
//! nas próximas entregas, processos e programas. Nesta entrega
//! (v0.2.0 "Kernel assume"), ele prova a passagem de controle:
//!
//! 1. O bootloader acende a abertura animada, carrega este kernel da
//!    partição EFI, monta o `BootInfo`, sai dos boot services do
//!    firmware e salta para cá — sem apagar a tela.
//! 2. O kernel confere o `BootInfo`, retoma a animação do frame
//!    seguinte (sem piscar, igual ao Windows) e toca o loop dela no
//!    ritmo original, já sem firmware nenhum por baixo.
//! 3. Apertar **Esc** mostra o modo detalhado DO KERNEL: mensagens
//!    próprias com dados reais que ele recebeu (memória do mapa do
//!    firmware, resolução da tela, hora do RTC). Esc de novo volta
//!    para a abertura animada.
//!
//! O teclado agora é lido direto do hardware (PS/2, módulo `teclado`)
//! e o tempo vem do contador de ciclos do processador (módulo
//! `tempo`): depois da saída dos boot services, o firmware não ajuda
//! mais — é exatamente essa a lição desta entrega.
//!
//! Regra do projeto: `unsafe` mínimo, justificado e comentado; o resto
//! é Rust seguro. E o código se documenta em português, para o criador
//! aprender lendo o próprio código-fonte.
#![no_std]
#![no_main]

mod animacao;
mod teclado;
mod tela;
mod tempo;

use animacao::{assets, Animacao, DICA_ALPHA, SUBTITULO_ALPHA, TITULO_ALPHA};
use comum::{BootInfo, RegiaoMemoria, MEMORIA_LIVRE};
use core::fmt::Write as _;
use core::panic::PanicInfo;
use tela::{escrever_texto, largura_texto, Tela, BRANCO, LILAS, PRETO, ROXO_SUAVE, VERDE_OK};

/// Ponto de entrada do kernel. O bootloader salta para cá já com uma
/// pilha própria montada e o endereço do `BootInfo` no registrador que
/// a convenção de chamada do Rust espera para o primeiro argumento.
///
/// Daqui não se volta: o kernel é o dono da máquina até desligar.
#[no_mangle]
extern "C" fn _start(boot_info: *const BootInfo) -> ! {
    // SAFETY: o bootloader montou o BootInfo numa página reservada e
    // passou o endereço dele ao saltar para cá; a página continua
    // válida depois da saída dos boot services porque foi alocada como
    // memória do carregador (LoaderData), que o firmware não reutiliza.
    let info = unsafe { &*boot_info };

    // Confere a assinatura do contrato: se não for o BootInfo esperado,
    // parar é melhor do que desenhar lixo na tela do criador.
    if info.assinatura != comum::ASSINATURA || info.versao != comum::VERSAO {
        parar();
    }

    let tela = Tela::do_boot_info(info);

    // Retoma a animação do frame seguinte ao que o bootloader deixou
    // na tela. Não desenhamos fundo nem textos: eles já estão lá, e é
    // isso que faz a transição não piscar.
    let mut animacao = Animacao::retomar(info.animacao);

    // Loop principal desta entrega: animação da abertura em loop, com
    // Esc alternando o modo detalhado do kernel.
    loop {
        let duracao_ms = animacao.desenhar_proximo(&tela);
        if tempo::esperar_com_esc(duracao_ms) {
            desenhar_detalhado(&tela, info);
            aguardar_esc_para_voltar();
            desenhar_abertura(&tela, &animacao);
        }
    }
}

/// Redesenha a parte fixa da abertura (fundo e textos) ao voltar do
/// modo detalhado, idêntica ao conceito aprovado. A logo volta a ser
/// desenhada frame a frame pelo loop principal, na mesma posição.
fn desenhar_abertura(tela: &Tela, animacao: &Animacao) {
    let estado = animacao.estado;
    tela.preencher(PRETO);
    let nome_topo = estado.topo + estado.tamanho as i32 + tela.altura as i32 * 3 / 100;
    tela.texto_mascara(TITULO_ALPHA, assets::TITULO, estado.centro_x, nome_topo, BRANCO);
    tela.texto_mascara(
        SUBTITULO_ALPHA,
        assets::SUBTITULO,
        estado.centro_x,
        nome_topo + assets::TITULO.1 as i32 + 18,
        LILAS,
    );
    tela.texto_mascara(
        DICA_ALPHA,
        assets::DICA,
        estado.centro_x,
        tela.altura as i32 - assets::DICA.1 as i32 - 36,
        ROXO_SUAVE,
    );
}

/// Um texto pequeno montado na pilha, sem alocador: o kernel ainda não
/// tem gerenciador de memória para pedir String. 128 bytes chegam para
/// qualquer linha do modo detalhado.
struct Linha {
    buffer: [u8; 128],
    tamanho: usize,
}

impl Linha {
    fn nova() -> Linha {
        Linha {
            buffer: [0; 128],
            tamanho: 0,
        }
    }

    fn texto(&self) -> &str {
        // O buffer só recebe texto UTF-8 válido via `write!`.
        core::str::from_utf8(&self.buffer[..self.tamanho]).unwrap_or("")
    }
}

impl core::fmt::Write for Linha {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let bytes = s.as_bytes();
        let cabe = bytes.len().min(self.buffer.len() - self.tamanho);
        self.buffer[self.tamanho..self.tamanho + cabe].copy_from_slice(&bytes[..cabe]);
        self.tamanho += cabe;
        Ok(())
    }
}

/// Soma a memória do mapa que o bootloader entregou: total descrito e
/// quanto está livre para o kernel usar, em MiB.
fn memoria_mib(info: &BootInfo) -> (u64, u64) {
    // SAFETY: o bootloader alocou o vetor de regiões em memória do
    // carregador e entregou endereço e quantidade no BootInfo; ele
    // continua válido após a saída dos boot services.
    let regioes = unsafe {
        core::slice::from_raw_parts(
            info.mapa_memoria as *const RegiaoMemoria,
            info.mapa_memoria_len as usize,
        )
    };
    let mut total_paginas = 0u64;
    let mut livre_paginas = 0u64;
    for regiao in regioes {
        // Total de RAM: só regiões de memória comum (código/dados do
        // carregador, boot services e livre). O mapa também descreve
        // regiões de dispositivos gigantes que não são RAM.
        if matches!(regiao.tipo, 1 | 2 | 3 | 4 | MEMORIA_LIVRE) && regiao.inicio < 0x1_0000_0000 {
            total_paginas += regiao.paginas;
        }
        if regiao.tipo == MEMORIA_LIVRE {
            livre_paginas += regiao.paginas;
        }
    }
    // Página de 4 KiB: 256 páginas = 1 MiB.
    (total_paginas / 256, livre_paginas / 256)
}

/// Desenha o modo detalhado DO KERNEL: fundo preto, título e as
/// mensagens próprias do kernel, com os dados reais do `BootInfo`.
///
/// Repare na diferença para o modo detalhado do bootloader: lá as
/// mensagens eram do firmware carregando; aqui quem fala é o kernel,
/// já dono da máquina, mostrando o que recebeu e o que já sabe fazer
/// sozinho (tela, teclado PS/2, tempo pelo TSC).
fn desenhar_detalhado(tela: &Tela, info: &BootInfo) {
    tela.preencher(PRETO);
    let margem_x = tela.largura as i32 * 8 / 100;
    let mut y = tela.altura as i32 * 10 / 100;
    let altura_linha = 40;

    escrever_texto(tela, "4UOS · modo detalhado · kernel", margem_x, y, BRANCO);
    y += altura_linha + 24;

    let (total_mib, livre_mib) = memoria_mib(info);
    let mut linhas: [Linha; 8] = core::array::from_fn(|_| Linha::nova());
    let _ = write!(linhas[0], "Kernel assumiu: boot services encerrados");
    let _ = write!(
        linhas[1],
        "Tela herdada do bootloader: {}x{} pixels",
        info.largura, info.altura
    );
    let _ = write!(
        linhas[2],
        "Animação continuada sem piscar, do frame {}",
        info.animacao.frame_atual
    );
    let _ = write!(
        linhas[3],
        "Mapa de memória: {} regiões, {} MiB no total",
        info.mapa_memoria_len, total_mib
    );
    let _ = write!(linhas[4], "Memória livre para o kernel: {} MiB", livre_mib);
    if info.hora.valida == 1 {
        let _ = write!(
            linhas[5],
            "Relógio do firmware (RTC): {:02}/{:02}/{} {:02}:{:02}:{:02}",
            info.hora.dia,
            info.hora.mes,
            info.hora.ano,
            info.hora.hora,
            info.hora.minuto,
            info.hora.segundo
        );
    } else {
        let _ = write!(linhas[5], "Relógio do firmware (RTC): não lido");
    }
    let _ = write!(linhas[6], "Teclado PS/2 e tempo pelo TSC, sem firmware");
    let _ = write!(linhas[7], "Próxima etapa: entrada e relógio de hardware");

    for linha in linhas.iter() {
        // "[ OK ]" verde, como o log do Linux, e a mensagem em branco.
        escrever_texto(tela, "[ OK ] ", margem_x, y, VERDE_OK);
        escrever_texto(
            tela,
            linha.texto(),
            margem_x + largura_texto("[ OK ] ") as i32,
            y,
            BRANCO,
        );
        y += altura_linha;
    }

    y += 18;
    escrever_texto(
        tela,
        "Pressione Esc para voltar à abertura",
        margem_x,
        y,
        LILAS,
    );
}

/// Fica no modo detalhado até o Esc ser apertado de novo, drenando a
/// fila antes e depois para o mesmo aperto não fechar a tela na hora
/// (mesmo cuidado que o bootloader tinha).
fn aguardar_esc_para_voltar() {
    drenar_esc();
    while !tempo::esperar_com_esc(50) {}
    drenar_esc();
}

/// Espera 300 ms descartando Esc repetido (segurar a tecla gera vários
/// apertos no PS/2; sem drenar, a tela alternaria sozinha).
fn drenar_esc() {
    for _ in 0..6 {
        let _ = teclado::esc_pressionado();
        tempo::esperar(50);
    }
    let _ = teclado::esc_pressionado();
}

/// Dorme o processador para sempre, sem gastar energia.
fn parar() -> ! {
    loop {
        // SAFETY: `hlt` só pausa o processador até a próxima
        // interrupção; o loop garante que nunca "retornamos" daqui.
        unsafe {
            core::arch::asm!("hlt", options(nomem, nostack));
        }
    }
}

#[panic_handler]
fn panico(_info: &PanicInfo) -> ! {
    parar();
}
