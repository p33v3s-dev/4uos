//! Porta serial (COM1): o diário de bordo do kernel.
//!
//! Escrever na serial não aparece na tela do usuário: vai para o log do
//! QEMU/painel. Serve para provar, de fora, em que etapa o boot está
//! ("login pronto", "área de trabalho") sem depender de screenshot.

//!
//! Quem chama: o `main.rs` nos marcos do boot e em cliques (prova de
//! fora, no log do QEMU/painel) e o tratador de pânico. Entrega: linhas
//! de texto no log serial. NÃO faz: não aparece na tela do usuário,
//! não lê nada de volta e não é console interativo — é só diário de
//! bordo para diagnóstico, o equivalente ao `println!` de depuração
//! de quem ainda não tem sistema operacional por baixo.
use super::teclado::{escrever_porta, ler_porta};

/// Porta base da COM1.
/// Porta base da COM1; os registros da UART são deslocamentos dela
/// (+1 interrupções/divisor, +2 FIFO, +3 formato, +4 modem, +5 estado).
const COM1: u16 = 0x3F8;
static mut INICIALIZADA: bool = false;

/// Prepara a serial (115200 8N1, o padrão de diagnóstico).
/// Prepara a serial uma única vez (115200, 8N1: o padrão de log).
///
/// Passo a passo da configuração da UART 16550:
/// 1. Desligar interrupções da serial: ninguém vai atendê-las; nós
///    escrevemos por sondagem quando queremos registrar.
/// 2. Ligar o bit DLAB (registro +3 = 0x80): ele troca o significado
///    das portas +0/+1 para "divisor de velocidade". Sem esse passo,
///    escrever o divisor mandaria bytes de texto para o log.
/// 3. Divisor 1 = 115200 bits/s, a velocidade clássica que o QEMU e
///    qualquer terminal serial esperam por padrão.
/// 4. Desligar o DLAB já escolhendo o formato 8N1 (8 bits de dados,
///    sem paridade, 1 bit de parada): é o formato que o outro lado
///    usa para fatiar os bytes; formato diferente = texto embaralhado.
/// 5. Ligar e limpar a FIFO (fila interna de 16 bytes): sem ela,
///    teríamos que esperar a cada byte com muito mais rigor.
/// 6. Ligar DTR/RTS: sinais de "estou aqui" que alguns receptores
///    exigem antes de aceitar dados.
/// A marca `INICIALIZADA` evita reconfigurar a cada linha registrada,
/// o que poderia cortar uma transmissão no meio.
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
/// Escreve uma linha no log serial (acrescenta a quebra de linha).
///
/// Passo a passo por byte: esperar o transmissor esvaziar (bit 5 do
/// registro de estado +5) antes de escrever o próximo byte na porta
/// de dados. Escrever sem esperar sobrescreve o byte anterior ainda
/// não enviado e o log sai com letras faltando. O limite de giros
/// garante que uma serial ausente nunca trave o kernel: no pior caso
/// a linha sai truncada, mas o sistema continua.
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
