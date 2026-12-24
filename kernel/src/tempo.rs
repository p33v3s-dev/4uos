//! Tempo no kernel: esperar milissegundos sem firmware.
//!
//! No bootloader, quem esperava era o firmware (`Stall`). No kernel,
//! não há firmware: precisamos de um relógio do próprio processador.
//! O mais simples e onipresente é o TSC (Time Stamp Counter), um
//! contador que sobe a cada ciclo do processador, lido com a instrução
//! `rdtsc`. Para transformar ciclos em milissegundos, precisamos saber
//! quantos ciclos cabem num milissegundo — a frequência do TSC.
//!
//! Descobrimos a frequência perguntando ao processador (CPUID folha
//! 0x15/0x16, quando ele informa) e, se ele não souber dizer, usamos
//! um valor típico de máquina virtual. O ritmo da animação não precisa
//! de precisão de laboratório: precisa parecer o ciclo original de 5 s.
//! O temporizador de verdade (PIT/APIC + interrupções) vem na v0.4.0.

//!
//! Quem chama: o laço principal e as transições do `main.rs`
//! (`agora_ms` para ritmar cenas, `esperar` para pausas curtas).
//! Entrega: um relógio monotônico em milissegundos e esperas curtas.
//! NÃO faz: não sabe a hora do dia (isso é o RTC, em
//! `drivers/relogio.rs`), não gera interrupções e não dorme a CPU de
//! verdade — `esperar` é espera ocupada, adequada só para pausas de
//! poucos milissegundos nesta entrega.
/// Lê o contador de ciclos do processador (TSC).
/// Lê o TSC, o contador de ciclos do processador.
///
/// Passo a passo: a instrução `rdtsc` devolve o contador de 64 bits
/// partido em dois registradores de 32 (`eax` = metade baixa, `edx` =
/// metade alta); juntamos com deslocamento de 32 bits. `unsafe`
/// justificado: é instrução de máquina via `asm!`; declaramos saídas
/// e que não toca memória/pilha nem altera flags, para o compilador
/// poder reordenar o resto com segurança. O contador só sobe — por
/// isso serve para medir intervalos, nunca para saber "que horas são".
fn ler_tsc() -> u64 {
    let baixo: u32;
    let alto: u32;
    // SAFETY: `rdtsc` só lê o contador de ciclos; não altera estado
    // nenhum além dos registradores de saída declarados.
    unsafe {
        core::arch::asm!(
            "rdtsc",
            out("eax") baixo,
            out("edx") alto,
            options(nomem, nostack, preserves_flags)
        );
    }
    ((alto as u64) << 32) | baixo as u64
}

/// Pergunta ao processador uma folha do CPUID e devolve (eax, ebx, ecx, edx).
/// Pergunta uma "folha" de informações ao processador (CPUID).
///
/// Entrada: número da folha. Saída: os quatro registradores de
/// resposta. O detalhe não óbvio: o CPUID escreve em `rbx`, mas o
/// Rust reserva `rbx` para si; por isso empurramos (`push`) o valor
/// antigo, copiamos a resposta para outro registrador e restauramos
/// (`pop`). Sem esse cuidado, corromperíamos uma variável do
/// compilador e o erro apareceria longe daqui, sem explicação.
fn cpuid(folha: u32) -> (u32, u32, u32, u32) {
    let (eax, ebx, ecx, edx): (u32, u32, u32, u32);
    // SAFETY: CPUID só lê informações do processador. O registrador rbx
    // é reservado pelo Rust, então guardamos/restauramos à mão.
    unsafe {
        core::arch::asm!(
            "push rbx",
            "cpuid",
            "mov {ebx_saida:e}, ebx",
            "pop rbx",
            ebx_saida = out(reg) ebx,
            inout("eax") folha => eax,
            out("ecx") ecx,
            out("edx") edx,
            options(nostack)
        );
    }
    (eax, ebx, ecx, edx)
}

/// Ciclos do TSC por milissegundo, descobertos uma vez e guardados.
/// Zero = ainda não descobrimos.
///
/// SAFETY do `static mut`: uma única linha de execução nesta entrega.
/// Frequência do TSC já descoberta (0 = ainda não).
/// Guardar evita perguntar ao processador a cada leitura de tempo;
/// `static mut` é seguro aqui pela mesma razão dos outros buffers:
/// uma única linha de execução nesta entrega.
static mut CICLOS_POR_MS: u64 = 0;

/// Descobre a frequência do TSC, em ciclos por milissegundo.
///
/// Ordem de tentativa, do mais confiável ao chute educado:
/// 1. CPUID 0x15: o processador diz a razão TSC/cristal e a frequência
///    do cristal — frequência exata.
/// 2. CPUID 0x16: frequência base do processador em MHz (o TSC moderno
///    anda junto com ela).
/// 3. 2.000.000 ciclos/ms (2 GHz), típico de VM — a animação fica no
///    ritmo certo mesmo sem a resposta do processador.
/// Descobre quantos ciclos do TSC cabem em 1 milissegundo.
///
/// Passo a passo da calibração (do mais confiável ao chute):
/// 1. Se já descobrimos antes, devolver o guardado.
/// 2. Perguntar a folha máxima do CPUID: pedir uma folha que o
///    processador não tem devolve lixo, então conferimos antes.
/// 3. Folha 0x15: razão TSC/cristal e frequência do cristal dão a
///    frequência exata (cristal × numerador ÷ denominador; ÷1000
///    passa de Hz para ciclos por milissegundo).
/// 4. Folha 0x16: frequência base em MHz; MHz × 1000 = ciclos/ms,
///    porque 1 MHz é 1 ciclo por microssegundo.
/// 5. Se nada respondeu (comum em emulação), assumir 2 GHz: a
///    animação pode ficar um pouco rápida/lenta, mas nunca trava
///    nem divide por zero — que é o que quebraria de verdade.
/// Guardamos o resultado antes de devolver (passo 1 das próximas).
fn ciclos_por_ms() -> u64 {
    // SAFETY: uma única linha de execução (ver CICLOS_POR_MS).
    let guardado = unsafe { CICLOS_POR_MS };
    if guardado != 0 {
        return guardado;
    }
    let mut ciclos = 0u64;
    // Folha máxima suportada: não adianta perguntar o que não existe.
    let (folha_maxima, _, _, _) = cpuid(0);
    if folha_maxima >= 0x15 {
        let (denominador, numerador, cristal_hz, _) = cpuid(0x15);
        if denominador != 0 && numerador != 0 && cristal_hz != 0 {
            // TSC = cristal * numerador / denominador.
            ciclos = cristal_hz as u64 * numerador as u64 / denominador as u64 / 1000;
        }
    }
    if ciclos == 0 && folha_maxima >= 0x16 {
        let (base_mhz, _, _, _) = cpuid(0x16);
        if base_mhz != 0 {
            ciclos = base_mhz as u64 * 1000; // MHz -> ciclos por ms
        }
    }
    if ciclos == 0 {
        ciclos = 2_000_000;
    }
    // SAFETY: uma única linha de execução (ver CICLOS_POR_MS).
    unsafe {
        CICLOS_POR_MS = ciclos;
    }
    ciclos
}

/// Milissegundos desde que o kernel começou a contar (relógio
/// monotônico pelo TSC): serve para ritmar animação, fade e o
/// redesenho de cada segundo sem depender da hora do RTC.
/// Milissegundos desde um ponto arbitrário (o TSC não tem "zero"
/// conhecido): só diferenças entre duas leituras fazem sentido.
/// É o relógio de ritmo das cenas — fade, cursor piscando, segundo
/// do relógio — sem depender da hora real do RTC.
pub fn agora_ms() -> u64 {
    ler_tsc() / ciclos_por_ms()
}

/// Espera `ms` milissegundos (drenagem de tecla, pausas curtas).
/// Espera ocupada de `ms` milissegundos.
///
/// Passo a passo: calculamos o alvo em ciclos (agora + frequência ×
/// ms) e giramos lendo o TSC até passar dele. A instrução `pause`
/// dentro do giro é uma dica ao processador de que estamos esperando:
/// gasta menos energia e não atrapalha o outro fio do núcleo. Sem o
/// alvo em ciclos (comparando em ms), a resolução de 1 ms faria
/// esperas curtas durarem até o dobro. Não usar para esperas longas:
/// a CPU fica acordada o tempo todo.
pub fn esperar(ms: u32) {
    let alvo = ler_tsc() + ciclos_por_ms() * ms as u64;
    while ler_tsc() < alvo {
        // SAFETY: `pause` é só uma dica de espera (ver acima).
        unsafe {
            core::arch::asm!("pause", options(nomem, nostack, preserves_flags));
        }
    }
}
