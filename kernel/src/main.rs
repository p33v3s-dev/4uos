//! Kernel do 4UOS — o coração do sistema operacional.
//!
//! O bootloader acende a abertura animada, carrega este kernel, entrega
//! o `BootInfo`, sai dos boot services e salta para cá sem apagar a
//! tela. Daqui em diante quem manda é o kernel:
//!
//! 1. **Abertura**: continua a animação da logo do frame seguinte, sem
//!    piscar (igual ao Windows). **Esc** alterna o modo detalhado.
//! 2. **Login** (v0.3.0): após alguns segundos, fade suave para a tela
//!    de login idêntica ao Windows no layout, com arte própria. Senha
//!    de demonstração pública nesta entrega; hash é a v0.5.0.
//! 3. **Área de trabalho**: barra estilo KDE, janela do programa
//!    relógio arrastável, mouse PS/2 e relógio de hardware (RTC).
//! 4. **Shell de texto**: Ctrl+Alt+F2 abre o console só com login
//!    (RF-11) e Ctrl+Alt+F1 volta à tela gráfica como estava.
//!
//! Organização (projeto lógico, etapa 5): `drivers/` fala com o
//! hardware (tela, teclado, mouse, relógio, serial), `shell/` é a
//! interface (login, desktop, console) e este arquivo é o maestro que
//! entrega teclas e mouse para a tela certa.
//!
//! Regra do projeto: `unsafe` mínimo, justificado e comentado; o resto
//! é Rust seguro, documentado em português para o criador aprender
//! lendo o próprio código-fonte.
#![no_std]
#![no_main]

mod animacao;
mod drivers;
mod shell;
mod tempo;

use animacao::{assets, Animacao, DICA_ALPHA, SUBTITULO_ALPHA, TITULO_ALPHA};
use comum::{BootInfo, RegiaoMemoria, MEMORIA_LIVRE};
use core::fmt::Write as _;
use core::panic::PanicInfo;
use drivers::tela::{
    escrever_texto, largura_texto, Tela, BRANCO, LILAS, PRETO, ROXO_SUAVE, VERDE_OK,
};
use drivers::teclado::Tecla;
use drivers::Entrada;
use shell::console::Console;
use shell::desktop::Desktop;
use shell::login::Login;
use shell::Linha;

/// Quanto tempo a abertura animada fica antes do fade para o login
/// (contando a partir da entrega ao kernel; o bootloader já tocou os
/// primeiros frames).
const ABERTURA_MS: u64 = 2600;
/// Duração do fade entre telas.
const FADE_MS: u64 = 450;

/// Para onde voltar ao sair do modo detalhado ou do console.
#[derive(Clone, Copy, PartialEq)]
enum Volta {
    Abertura,
    Login,
    Desktop,
}

/// A tela que está no comando agora.
#[derive(Clone, Copy, PartialEq)]
enum Modo {
    Abertura,
    Detalhado(Volta),
    Login,
    Desktop,
    Console(Volta),
}

/// Uma tecla com as modificadoras do instante em que foi apertada
/// (é assim que reconhecemos Ctrl+Alt+F1/F2).
#[derive(Clone, Copy)]
struct EventoTecla {
    tecla: Tecla,
    ctrl: bool,
    alt: bool,
}

#[no_mangle]
extern "C" fn _start(boot_info: *const BootInfo) -> ! {
    // SAFETY: o bootloader montou o BootInfo numa página reservada e
    // passou o endereço dele ao saltar para cá; continua válido após a
    // saída dos boot services (memória do carregador).
    let info = unsafe { &*boot_info };
    if info.assinatura != comum::ASSINATURA || info.versao != comum::VERSAO {
        parar();
    }
    let tela = Tela::do_boot_info(info);
    drivers::serial::registrar("4UOS kernel: assumiu, ambiente grafico v0.3.0");
    drivers::mouse::inicializar();
    let mut entrada = Entrada::nova(tela.canvas_largura as i32, tela.canvas_altura as i32);
    let mut animacao = Animacao::retomar(info.animacao);

    // Fundo fixo da abertura (preto + textos do conceito), guardado para
    // recompor cada frame sem redesenhar os textos.
    desenhar_fundo_abertura(&tela, &animacao);
    tela.salvar_fundo();

    let mut modo = Modo::Abertura;
    let inicio = tempo::agora_ms();
    let mut abertura_restante_ms = ABERTURA_MS;
    let mut login = Login::novo();
    let mut desktop = Desktop::novo(&tela);
    let mut console = Console::novo();
    let mut sujo = true; // cena precisa redesenhar
    let mut ultimo_segundo = u8::MAX;
    let mut ultimo_piscar = 0u64;
    let mut ultimo_quadro_desktop = 0u64;

    loop {
        // -- Coleta entrada (teclado + mouse) sem travar ----------------
        let mut eventos: [Option<EventoTecla>; 24] = [None; 24];
        let mut total_eventos = 0usize;
        let mouse_mudou = entrada.sondar(|tecla, teclado| {
            if total_eventos < eventos.len() {
                eventos[total_eventos] = Some(EventoTecla {
                    tecla,
                    ctrl: teclado.ctrl,
                    alt: teclado.alt,
                });
                total_eventos += 1;
            }
        });
        let clique = entrada.consumir_clique();
        let soltou = entrada.consumir_soltou();
        let agora_ms = tempo::agora_ms();

        // -- Teclas ------------------------------------------------------
        for evento in eventos.iter().flatten() {
            // Ctrl+Alt+F2 abre o Shell; Ctrl+Alt+F1 volta (RF-11).
            if evento.ctrl && evento.alt {
                match evento.tecla {
                    Tecla::Funcao(2) if modo == Modo::Login || modo == Modo::Desktop => {
                        let volta = if modo == Modo::Login {
                            Volta::Login
                        } else {
                            Volta::Desktop
                        };
                        modo = Modo::Console(volta);
                        drivers::serial::registrar("4UOS kernel: shell de texto (Ctrl+Alt+F2)");
                        sujo = true;
                        continue;
                    }
                    Tecla::Funcao(1) => {
                        if let Modo::Console(volta) = modo {
                            modo = match volta {
                                Volta::Login => {
                                    preparar_fundo_login(&tela);
                                    Modo::Login
                                }
                                Volta::Desktop => {
                                    preparar_fundo_desktop(&tela);
                                    Modo::Desktop
                                }
                                Volta::Abertura => Modo::Abertura,
                            };
                            sujo = true;
                            continue;
                        }
                    }
                    _ => {}
                }
            }

            match modo {
                Modo::Abertura => {
                    if evento.tecla == Tecla::Esc {
                        modo = Modo::Detalhado(Volta::Abertura);
                        desenhar_detalhado(&tela, info);
                        tela.apresentar();
                    }
                }
                Modo::Detalhado(volta) => {
                    if evento.tecla == Tecla::Esc {
                        modo = match volta {
                            Volta::Abertura => {
                                desenhar_fundo_abertura(&tela, &animacao);
                                tela.salvar_fundo();
                                Modo::Abertura
                            }
                            Volta::Login => {
                                preparar_fundo_login(&tela);
                                Modo::Login
                            }
                            Volta::Desktop => {
                                preparar_fundo_desktop(&tela);
                                Modo::Desktop
                            }
                        };
                        sujo = true;
                    }
                }
                Modo::Login => match evento.tecla {
                    Tecla::Esc => {
                        modo = Modo::Detalhado(Volta::Login);
                        desenhar_detalhado(&tela, info);
                        tela.apresentar();
                    }
                    Tecla::Caractere(c) => {
                        login.digitar(c);
                        sujo = true;
                    }
                    Tecla::Backspace => {
                        login.apagar();
                        sujo = true;
                    }
                    Tecla::Enter => {
                        if tentar_login(&tela, &mut login, &mut desktop, agora_ms) {
                            modo = Modo::Desktop;
                        }
                        sujo = true;
                    }
                    _ => {}
                },
                Modo::Desktop => {
                    if evento.tecla == Tecla::Esc && desktop.menu_aberto {
                        desktop.menu_aberto = false;
                        sujo = true;
                    }
                }
                Modo::Console(_) => match evento.tecla {
                    Tecla::Caractere(c) => {
                        console.digitar(c);
                        sujo = true;
                    }
                    Tecla::Backspace => {
                        console.apagar();
                        sujo = true;
                    }
                    Tecla::Enter => {
                        console.confirmar();
                        sujo = true;
                    }
                    _ => {}
                },
            }
        }

        // -- Mouse -------------------------------------------------------
        if mouse_mudou && (modo == Modo::Login || modo == Modo::Desktop) {
            sujo = true;
        }
        if clique {
            let (mx, my) = (entrada.mouse.x, entrada.mouse.y);
            match modo {
                Modo::Login => {
                    if shell::login::botao_entrar(&tela).contem(mx, my)
                        && tentar_login(&tela, &mut login, &mut desktop, agora_ms)
                    {
                        modo = Modo::Desktop;
                    }
                    sujo = true;
                }
                Modo::Desktop => {
                    clicar_desktop(&tela, &mut desktop, mx, my);
                    sujo = true;
                }
                _ => {}
            }
        }
        if modo == Modo::Desktop {
            if let Some((dx, dy)) = desktop.arrasto {
                if entrada.mouse.esquerdo {
                    let janela = &mut desktop.relogio;
                    janela.x = (entrada.mouse.x - dx)
                        .clamp(-janela.largura + 120, tela.canvas_largura as i32 - 80);
                    janela.y = (entrada.mouse.y - dy)
                        .clamp(0, tela.canvas_altura as i32 - shell::desktop::BARRA_ALTURA - 40);
                    sujo = true;
                }
                if soltou {
                    desktop.arrasto = None;
                }
            }
        }

        // -- Desenho por modo ---------------------------------------------
        match modo {
            Modo::Abertura => {
                // Um frame da animação, no ritmo original, vigiando o
                // tempo total antes do fade para o login.
                tela.restaurar_fundo();
                let duracao = animacao.desenhar_proximo(&tela) as u64;
                tela.apresentar();
                // O frame fica na tela pela duração original do GIF; o
                // Esc é processado no topo do laço (atraso máximo de um
                // frame, imperceptível).
                tempo::esperar(duracao as u32);
                abertura_restante_ms = abertura_restante_ms.saturating_sub(duracao);
                if abertura_restante_ms == 0 {
                    preparar_fundo_login(&tela);
                    shell::login::desenhar(&tela, &login, tempo::agora_ms());
                    tela.cursor(entrada.mouse.x, entrada.mouse.y);
                    fade(&tela);
                    modo = Modo::Login;
                    drivers::serial::registrar("4UOS kernel: login pronto");
                    sujo = true;
                }
                let _ = inicio;
            }
            Modo::Detalhado(_) => {
                tempo::esperar(8);
            }
            Modo::Login => {
                // Cursor piscante e tremor pedem redesenho periódico.
                if agora_ms / 530 != ultimo_piscar {
                    ultimo_piscar = agora_ms / 530;
                    sujo = true;
                }
                if login.tremor_inicio_ms > 0
                    && agora_ms.saturating_sub(login.tremor_inicio_ms) < 400
                {
                    sujo = true;
                }
                if sujo {
                    shell::login::desenhar(&tela, &login, agora_ms);
                    tela.cursor(entrada.mouse.x, entrada.mouse.y);
                    tela.apresentar();
                    sujo = false;
                }
                tempo::esperar(8);
            }
            Modo::Desktop => {
                let agora = drivers::relogio::agora();
                if agora.segundo != ultimo_segundo {
                    ultimo_segundo = agora.segundo;
                    sujo = true;
                }
                // Ponteiro dos segundos suave: redesenha 4x por segundo
                // enquanto a janela do relógio está visível (emulação
                // sem KVM agradece; no hardware real sobra fôlego).
                if desktop.relogio.aberta
                    && !desktop.relogio.minimizada
                    && agora_ms - ultimo_quadro_desktop >= 250
                {
                    ultimo_quadro_desktop = agora_ms;
                    sujo = true;
                }
                if sujo {
                    let fracao = (agora_ms % 1000) as u32;
                    shell::desktop::desenhar(&tela, &desktop, agora, fracao);
                    tela.cursor(entrada.mouse.x, entrada.mouse.y);
                    tela.apresentar();
                    sujo = false;
                }
                tempo::esperar(8);
            }
            Modo::Console(_) => {
                if agora_ms / 530 != ultimo_piscar {
                    ultimo_piscar = agora_ms / 530;
                    sujo = true;
                }
                if sujo {
                    shell::console::desenhar(&tela, &console, agora_ms);
                    tela.apresentar();
                    sujo = false;
                }
                tempo::esperar(8);
            }
        }
    }
}

/// Confere a senha do login; se certa, faz o fade para a área de
/// trabalho (já com a janela do relógio aberta, como no conceito).
/// Se errada, treme o campo e mostra a dica da demonstração.
fn tentar_login(tela: &Tela, login: &mut Login, desktop: &mut Desktop, agora_ms: u64) -> bool {
    if login.tentar_entrar() {
        preparar_fundo_desktop(tela);
        desktop.relogio.abrir();
        desktop.menu_aberto = false;
        let agora = drivers::relogio::agora();
        shell::desktop::desenhar(tela, desktop, agora, (agora_ms % 1000) as u32);
        fade(tela);
        drivers::serial::registrar("4UOS kernel: area de trabalho pronta");
        true
    } else {
        login.erro_ate_ms = agora_ms + 3200;
        login.tremor_inicio_ms = agora_ms;
        false
    }
}

/// Cliques da área de trabalho: lançador, programas, janela e menu.
fn clicar_desktop(tela: &Tela, desktop: &mut Desktop, mx: i32, my: i32) {
    use shell::desktop::*;
    // Log de diagnóstico: onde o clique caiu (prova no QEMU/painel).
    let mut registro = Linha::nova();
    let _ = write!(registro, "4UOS kernel: clique em {},{}", mx, my);
    drivers::serial::registrar(registro.texto());
    // Menu aberto tem prioridade; clicar fora fecha.
    if desktop.menu_aberto {
        if item_menu_relogio(tela).contem(mx, my) {
            desktop.relogio.abrir();
            desktop.menu_aberto = false;
            return;
        }
        if !menu_lancador(tela).contem(mx, my) && !botao_lancador(tela).contem(mx, my) {
            desktop.menu_aberto = false;
            return;
        }
    }
    if botao_lancador(tela).contem(mx, my) {
        desktop.menu_aberto = !desktop.menu_aberto;
        return;
    }
    if botao_programa_relogio(tela).contem(mx, my) || icone_desktop_relogio().contem(mx, my) {
        desktop.relogio.abrir();
        desktop.menu_aberto = false;
        return;
    }
    if desktop.relogio.aberta && botao_janela_relogio(tela).contem(mx, my) {
        desktop.relogio.minimizada = !desktop.relogio.minimizada;
        return;
    }
    // Janela do relógio: botões e arrasto pela barra de título.
    if desktop.relogio.aberta && !desktop.relogio.minimizada {
        let (minimizar, maximizar, fechar) = desktop.relogio.botoes();
        if fechar.contem(mx, my) {
            desktop.relogio.aberta = false;
            desktop.arrasto = None;
            return;
        }
        if minimizar.contem(mx, my) {
            desktop.relogio.minimizada = true;
            return;
        }
        if maximizar.contem(mx, my) {
            desktop.relogio.alternar_maximizar(tela);
            return;
        }
        if desktop.relogio.barra_titulo().contem(mx, my) && !desktop.relogio.maximizada {
            desktop.arrasto = Some((mx - desktop.relogio.x, my - desktop.relogio.y));
            drivers::serial::registrar("4UOS kernel: arrastando janela do relogio");
        }
    }
}

/// Fundo do login: papel de parede desfocado, guardado para recompor.
fn preparar_fundo_login(tela: &Tela) {
    tela.papel_de_parede(true);
    tela.salvar_fundo();
}

/// Fundo da área de trabalho: papel de parede nítido, guardado.
fn preparar_fundo_desktop(tela: &Tela) {
    tela.papel_de_parede(false);
    tela.salvar_fundo();
}

/// Fade de entrada da cena já composta no quadro reserva: apresenta a
/// mesma cena com brilho crescente, do preto até o normal.
fn fade(tela: &Tela) {
    let inicio = tempo::agora_ms();
    loop {
        let decorrido = tempo::agora_ms() - inicio;
        if decorrido >= FADE_MS {
            break;
        }
        let brilho = (decorrido * 255 / FADE_MS) as u32;
        tela.apresentar_brilho(brilho);
        tempo::esperar(16);
    }
    tela.apresentar();
}

/// Fundo fixo da abertura (preto + textos), idêntico ao conceito.
fn desenhar_fundo_abertura(tela: &Tela, animacao: &Animacao) {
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

/// Soma a memória do mapa entregue pelo bootloader, em MiB.
fn memoria_mib(info: &BootInfo) -> (u64, u64) {
    // SAFETY: vetor de regiões alocado pelo bootloader em memória do
    // carregador; continua válido após a saída dos boot services.
    let regioes = unsafe {
        core::slice::from_raw_parts(
            info.mapa_memoria as *const RegiaoMemoria,
            info.mapa_memoria_len as usize,
        )
    };
    let mut total_paginas = 0u64;
    let mut livre_paginas = 0u64;
    for regiao in regioes {
        if matches!(regiao.tipo, 1 | 2 | 3 | 4 | MEMORIA_LIVRE) && regiao.inicio < 0x1_0000_0000 {
            total_paginas += regiao.paginas;
        }
        if regiao.tipo == MEMORIA_LIVRE {
            livre_paginas += regiao.paginas;
        }
    }
    (total_paginas / 256, livre_paginas / 256)
}

/// Modo detalhado DO KERNEL (Esc): mensagens próprias com dados reais.
fn desenhar_detalhado(tela: &Tela, info: &BootInfo) {
    tela.preencher(PRETO);
    let margem_x = tela.canvas_largura as i32 * 8 / 100;
    let mut y = tela.canvas_altura as i32 * 10 / 100;
    let altura_linha = 40;
    escrever_texto(tela, "4UOS · modo detalhado · kernel", margem_x, y, BRANCO);
    y += altura_linha + 24;

    let (total_mib, livre_mib) = memoria_mib(info);
    let agora = drivers::relogio::agora();
    let mut linhas: [Linha; 9] = core::array::from_fn(|_| Linha::nova());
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
    let _ = write!(
        linhas[5],
        "Relógio de hardware (RTC): {:02}/{:02}/{} {:02}:{:02}:{:02}",
        agora.dia, agora.mes, agora.ano, agora.hora, agora.minuto, agora.segundo
    );
    let _ = write!(linhas[6], "Teclado e mouse PS/2 por sondagem, tempo pelo TSC");
    let _ = write!(linhas[7], "Ambiente gráfico: login, área de trabalho e relógio");
    let _ = write!(linhas[8], "Shell de texto com Ctrl+Alt+F2, volta com Ctrl+Alt+F1");
    for linha in linhas.iter() {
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
    escrever_texto(tela, "Pressione Esc para voltar", margem_x, y, LILAS);
}

/// Dorme o processador para sempre, sem gastar energia.
fn parar() -> ! {
    loop {
        // SAFETY: `hlt` só pausa até a próxima interrupção.
        unsafe {
            core::arch::asm!("hlt", options(nomem, nostack));
        }
    }
}

#[panic_handler]
fn panico(_info: &PanicInfo) -> ! {
    drivers::serial::registrar("4UOS kernel: PANICO");
    parar();
}
