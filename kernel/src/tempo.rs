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

/// Lê o contador de ciclos do processador (TSC).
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

/// Espera `ms` milissegundos vigiando o teclado em fatias curtas.
/// Devolve `true` se o Esc foi apertado durante a espera — é assim que
/// a abertura responde ao Esc sem parar a animação, igual ao bootloader.
pub fn esperar_com_esc(ms: u32) -> bool {
    let alvo = ler_tsc() + ciclos_por_ms() * ms as u64;
    loop {
        if crate::teclado::esc_pressionado() {
            return true;
        }
        if ler_tsc() >= alvo {
            return crate::teclado::esc_pressionado();
        }
        // `pause` avisa o processador que estamos esperando em laço:
        // economiza energia e não atrapalha o outro núcleo virtual.
        // SAFETY: `pause` é só uma dica de espera, sem efeito colateral.
        unsafe {
            core::arch::asm!("pause", options(nomem, nostack, preserves_flags));
        }
    }
}

/// Espera `ms` milissegundos sem olhar o teclado (drenagem do Esc).
pub fn esperar(ms: u32) {
    let alvo = ler_tsc() + ciclos_por_ms() * ms as u64;
    while ler_tsc() < alvo {
        // SAFETY: `pause` é só uma dica de espera (ver acima).
        unsafe {
            core::arch::asm!("pause", options(nomem, nostack, preserves_flags));
        }
    }
}
