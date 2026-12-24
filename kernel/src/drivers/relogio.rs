//! Relógio de hardware (RTC): data e hora de verdade, direto do chip.
//!
//! O RTC é o relógio que continua andando com o computador desligado
//! (bateria da placa-mãe). Fala pelas portas 0x70 (escolhe o registro)
//! e 0x71 (lê o valor). Os valores vêm em BCD (cada dígito decimal num
//! nibble) na configuração padrão — convertemos aqui.
//!
//! O bootloader já tinha lido a hora para o `BootInfo`, mas para o
//! relógio da barra e da janela andarem, o kernel lê o RTC sozinho,
//! uma vez por segundo. O TSC (módulo tempo) cuida dos intervalos
//! curtos; o RTC, da data/hora do mundo real.

use super::teclado::{escrever_porta, ler_porta};

/// Data e hora completas, já convertidas.
#[derive(Clone, Copy, PartialEq)]
pub struct DataHora {
    pub ano: u16,
    pub mes: u8,
    pub dia: u8,
    pub hora: u8,
    pub minuto: u8,
    pub segundo: u8,
}

/// Lê um registro do RTC.
fn ler_registro(registro: u8) -> u8 {
    // SAFETY: portas documentadas do RTC (0x70 índice, 0x71 dados);
    // bit 7 do índice desligado para não mexer no NMI.
    unsafe {
        escrever_porta(0x70, registro & 0x7F);
        ler_porta(0x71)
    }
}

/// Converte BCD (dois dígitos decimais por byte) para número comum.
fn bcd(valor: u8) -> u8 {
    (valor >> 4) * 10 + (valor & 0x0F)
}

/// Lê a data/hora atual do RTC, esperando a atualização interna do
/// chip terminar (bit 7 do registro 0x0A) para não ler valor rasgado.
pub fn agora() -> DataHora {
    for _ in 0..100_000 {
        if ler_registro(0x0A) & 0x80 == 0 {
            break;
        }
    }
    let segundo = bcd(ler_registro(0x00));
    let minuto = bcd(ler_registro(0x02));
    let hora_bruta = ler_registro(0x04);
    let dia = bcd(ler_registro(0x07));
    let mes = bcd(ler_registro(0x08));
    let ano = 2000 + bcd(ler_registro(0x09)) as u16;
    // Registro B diz o formato: bit 1 = 24h, bit 2 = binário (não BCD).
    let registro_b = ler_registro(0x0B);
    let hora = if registro_b & 0x04 != 0 {
        hora_bruta & 0x7F
    } else {
        bcd(hora_bruta & 0x7F)
    };
    // Modo 12h: bit 7 marca PM.
    let hora = if registro_b & 0x02 == 0 && hora_bruta & 0x80 != 0 {
        (hora % 12) + 12
    } else {
        hora
    };
    DataHora {
        ano,
        mes: mes.clamp(1, 12),
        dia: dia.clamp(1, 31),
        hora: hora % 24,
        minuto: minuto % 60,
        segundo: segundo % 60,
    }
}

/// Dia da semana (0 = domingo) pela fórmula de Sakamoto — aritmética
/// pura sobre a data, sem tabela de calendário.
pub fn dia_da_semana(ano: u16, mes: u8, dia: u8) -> usize {
    const DESLOCAMENTOS: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let mut ano = ano as i32;
    if mes < 3 {
        ano -= 1;
    }
    ((ano + ano / 4 - ano / 100 + ano / 400 + DESLOCAMENTOS[(mes - 1) as usize] + dia as i32)
        % 7) as usize
}

/// Nome do dia da semana em português.
pub fn nome_dia_semana(ano: u16, mes: u8, dia: u8) -> &'static str {
    [
        "domingo",
        "segunda-feira",
        "terça-feira",
        "quarta-feira",
        "quinta-feira",
        "sexta-feira",
        "sábado",
    ][dia_da_semana(ano, mes, dia)]
}

/// Nome do mês em português.
pub fn nome_mes(mes: u8) -> &'static str {
    [
        "janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho",
        "agosto", "setembro", "outubro", "novembro", "dezembro",
    ][(mes.clamp(1, 12) - 1) as usize]
}
