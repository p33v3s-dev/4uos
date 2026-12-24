//! Porta serial (COM1): o diário de bordo do kernel.
//!
//! Escrever na serial não aparece na tela do usuário: vai para o log do
//! QEMU/painel. Serve para provar, de fora, em que etapa o boot está
//! ("login pronto", "área de trabalho") sem depender de screenshot.

use super::teclado::{escrever_porta, ler_porta};

/// Porta base da COM1.
const COM1: u16 = 0x3F8;
static mut INICIALIZADA: bool = false;

/// Prepara a serial (115200 8N1, o padrão de diagnóstico).
fn inicializar() {
    // SAFETY: portas documentadas da UART 16550 (COM1); uma única
    // linha de execução.
    unsafe {
        if INICIALIZADA {
            return;
        }
        INICIALIZADA = true;
        escrever_porta(COM1 + 1, 0x00); // sem interrupções
        escrever_porta(COM1 + 3, 0x80); // DLAB: acessar divisor
        escrever_porta(COM1, 0x01); // divisor 1 = 115200
        escrever_porta(COM1 + 1, 0x00);
        escrever_porta(COM1 + 3, 0x03); // 8 bits, sem paridade, 1 stop
        escrever_porta(COM1 + 2, 0xC7); // FIFO ligado e limpo
        escrever_porta(COM1 + 4, 0x0B); // DTR/RTS ligados
    }
}

/// Escreve uma linha no log serial.
pub fn registrar(mensagem: &str) {
    inicializar();
    for byte in mensagem.bytes().chain(core::iter::once(b'\n')) {
        // Espera o transmissor esvaziar (bit 5 do estado da linha).
        for _ in 0..100_000 {
            // SAFETY: porta de estado da COM1.
            if unsafe { ler_porta(COM1 + 5) } & 0x20 != 0 {
                break;
            }
        }
        // SAFETY: porta de dados da COM1.
        unsafe { escrever_porta(COM1, byte) }
    }
}
