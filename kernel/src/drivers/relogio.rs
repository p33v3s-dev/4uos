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

//!
//! Quem chama: o laço principal (uma vez por segundo, para a barra e
//! a janela) e o modo detalhado. Entrega: data/hora já convertidas e
//! nomes em português. NÃO faz: não acerta a hora, não usa fuso nem
//! horário de verão — mostra o que o chip da placa-mãe guarda, que o
//! firmware mantém. Intervalos curtos são do TSC (`tempo.rs`), não
//! daqui: o RTC tem resolução de 1 segundo.
use super::teclado::{escrever_porta, ler_porta};

/// Data e hora completas, já convertidas.
#[derive(Clone, Copy, PartialEq)]
/// Data e hora completas, já em números comuns (não BCD).
/// Quem desenha não precisa saber como o chip guarda os valores.
pub struct DataHora {
    pub ano: u16,
    pub mes: u8,
    pub dia: u8,
    pub hora: u8,
    pub minuto: u8,
    pub segundo: u8,
}

/// Lê um registro do RTC.
/// Lê um registro do RTC: escreve o índice em 0x70, lê o valor em 0x71.
///
/// Passo a passo: o RTC tem dezenas de registros mas só duas portas;
/// a primeira escrita escolhe "qual registro", a leitura seguinte traz
/// o valor dele. O `& 0x7F` mantém o bit 7 do índice desligado: esse
/// bit controla o NMI (interrupção não mascarável) e mexer nele sem
/// querer poderia travar a máquina. `unsafe` justificado: portas
/// documentadas do RTC, valores conforme o manual do chip.
fn ler_registro(registro: u8) -> u8 {
    // SAFETY: portas documentadas do RTC (0x70 índice, 0x71 dados);
    // bit 7 do índice desligado para não mexer no NMI.
    unsafe {
        escrever_porta(0x70, registro & 0x7F);
        ler_porta(0x71)
    }
}

/// Converte BCD (dois dígitos decimais por byte) para número comum.
/// Converte BCD para número comum.
///
/// BCD guarda um dígito decimal por metade do byte: 0x59 significa
/// "59", não oitenta e nove. A conta separa as metades: a alta é a
/// dezena (`>> 4` traz para baixo, ×10), a baixa é a unidade
/// (`& 0x0F` isola). Sem converter, 59 segundos virariam 89 na tela.
fn bcd(valor: u8) -> u8 {
    (valor >> 4) * 10 + (valor & 0x0F)
}

/// Lê a data/hora atual do RTC, esperando a atualização interna do
/// chip terminar (bit 7 do registro 0x0A) para não ler valor rasgado.
/// Lê a data/hora atual do RTC, sem valor rasgado.
///
/// Passo a passo:
/// 1. Esperar a atualização interna terminar: uma vez por segundo o
///    chip recalcula os registros; ler no meio pode misturar metade
///    do segundo velho com metade do novo (ex.: 23:59:60 ou voltar
///    no tempo). O bit 7 do registro 0x0A avisa "atualizando"; só
///    lemos quando ele apaga. O limite de giros evita travar se o
///    chip não responder.
/// 2. Ler cada campo do seu registro (segundo 0x00, minuto 0x02,
///    hora 0x04, dia 0x07, mês 0x08, ano 0x09) convertendo de BCD.
///    O ano vem com dois dígitos; somamos 2000 (o chip não guarda o
///    século de forma confiável em todo hardware).
/// 3. Conferir o registro B: ele diz se os valores estão em BCD ou
///    binário e se a hora é 12h ou 24h. A hora é o campo delicado:
///    em modo 12h o bit 7 marca PM, então tiramos esse bit antes de
///    converter e somamos 12 se for tarde/noite. Ignorar isso
///    mostraria 3h da manhã às 15h.
/// 4. Limitar cada campo à faixa válida (`clamp`/resto): se o chip
///    entregar algo impossível, a tela mostra um valor são em vez de
///    quebrar ao indexar nome de mês ou desenhar ponteiro.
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
/// Dia da semana (0 = domingo) pela fórmula de Sakamoto.
///
/// Intuito: o RTC até guarda o dia da semana, mas nem todo firmware o
/// mantém certo; calcular da data é aritmética pura e sempre concorda
/// com o calendário. A tabela de deslocamentos resume os dias
/// acumulados de cada mês; janeiro/fevereiro contam como meses do ano
/// anterior na fórmula (por isso `ano -= 1`), truque que faz o dia
/// bissexto cair sempre no fim do "ano" da conta.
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
/// Nome do dia da semana em português, a partir da data.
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
/// Nome do mês em português; o `clamp` protege o índice da tabela
/// contra um mês impossível vindo do chip.
pub fn nome_mes(mes: u8) -> &'static str {
    [
        "janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho",
        "agosto", "setembro", "outubro", "novembro", "dezembro",
    ][(mes.clamp(1, 12) - 1) as usize]
}
