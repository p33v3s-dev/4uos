//! Teclado PS/2 lido direto pelo kernel, sem firmware.
//!
//! Depois que os boot services encerram, o Simple Text Input do UEFI
//! não existe mais: quem quiser teclado fala com o hardware. O caminho
//! clássico do PC é o controlador PS/2 (chip 8042): duas portas de
//! entrada/saída — 0x64 (estado/comando) e 0x60 (dados). Quando uma
//! tecla é apertada ou solta, o controlador guarda um "código de
//! varredura" (scancode) na porta 0x60 e acende o bit 0 da porta 0x64.
//!
//! Nesta entrega lemos por sondagem (polling): perguntamos o tempo todo
//! "chegou tecla?" enquanto a animação roda. Interrupções de verdade
//! (IRQ1) entram na v0.4.0, junto com o driver completo — aqui o
//! objetivo é o Esc do modo detalhado funcionar já no kernel.
//!
//! Scancodes são do conjunto 1 (o original do PC): apertar Esc é 0x01,
//! soltar é 0x81 (o mesmo código com o bit alto ligado). Só o aperto
//! interessa para alternar o modo detalhado.

/// Porta de estado do controlador PS/2 (leitura).
const PORTA_ESTADO: u16 = 0x64;
/// Porta de dados do controlador PS/2 (leitura dos scancodes).
const PORTA_DADOS: u16 = 0x60;
/// Bit do estado que diz "há um byte esperando na porta de dados".
const ESTADO_TEM_DADO: u8 = 0x01;
/// Scancode do aperto do Esc (conjunto 1).
const SCANCODE_ESC_APERTO: u8 = 0x01;

/// Lê um byte de uma porta de entrada/saída do processador.
///
/// SAFETY (de quem chama): portas de E/S são o canal direto com o
/// hardware; ler a porta errada pode ter efeito colateral. Aqui só
/// lemos 0x64/0x60, as portas documentadas do controlador PS/2.
unsafe fn ler_porta(porta: u16) -> u8 {
    let valor: u8;
    // SAFETY: `in` lê um byte da porta indicada; sem efeitos além do
    // que o próprio hardware faz ao ser lido (ver acima).
    unsafe {
        core::arch::asm!(
            "in al, dx",
            in("dx") porta,
            out("al") valor,
            options(nomem, nostack, preserves_flags)
        );
    }
    valor
}

/// Pergunta se o Esc foi apertado desde a última leitura.
///
/// Esvazia a fila do controlador (descartando as outras teclas: nesta
/// entrega só o Esc importa) e devolve `true` se algum aperto de Esc
/// apareceu. Nunca trava esperando: sem tecla, devolve `false` na
/// hora, porque a animação precisa continuar.
pub fn esc_pressionado() -> bool {
    let mut achou_esc = false;
    loop {
        // SAFETY: portas do controlador PS/2, como documentado acima.
        let estado = unsafe { ler_porta(PORTA_ESTADO) };
        if estado & ESTADO_TEM_DADO == 0 {
            break; // fila vazia: nada mais para ler agora
        }
        // SAFETY: idem — só lemos o dado porque o estado disse que há.
        let scancode = unsafe { ler_porta(PORTA_DADOS) };
        if scancode == SCANCODE_ESC_APERTO {
            achou_esc = true;
        }
    }
    achou_esc
}
