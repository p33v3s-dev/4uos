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
//!
//! Quem chama este arquivo: ninguém, no sentido comum — não há sistema
//! operacional por baixo para chamar o `main`. O bootloader carrega o
//! kernel na memória, prepara uma pilha nova, coloca o endereço do
//! `BootInfo` no primeiro argumento e salta para `_start` (abaixo).
//! A partir daí este arquivo é o maestro: ele não desenha quase nada
//! sozinho; ele decide qual tela está ativa, entrega cada tecla/clique
//! para a tela certa e manda redesenhar só quando algo mudou.
//!
//! O que este módulo entrega: o laço principal do sistema inteiro
//! (abertura → login → área de trabalho, com desvios para o modo
//! detalhado e para o console de texto) e as transições entre telas.
//! O que ele NÃO faz ainda: não há processos, interrupções, gerenciador
//! de memória nem chamadas de sistema — tudo roda neste único laço, por
//! sondagem (perguntando ao hardware "chegou algo?" várias vezes por
//! segundo). Isso é intencional nesta entrega de aprendizagem.
//!
//! Como ler o restante: cada função diz o intuito, o que recebe, o que
//! devolve e que efeitos causa; os conjuntos de comandos que só fazem
//! sentido juntos trazem um bloco "Passo a passo" numerado, explicando
//! a ordem e o que quebraria se um passo faltasse.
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

// As duas constantes abaixo são os únicos "relógios de cena" daqui:
// quanto tempo a abertura fica e quanto dura a transição suave (fade).
// Mexer nelas muda só o ritmo percebido, não a lógica das telas.
/// Quanto tempo a abertura animada fica antes do fade para o login
/// (contando a partir da entrega ao kernel; o bootloader já tocou os
/// primeiros frames).
const ABERTURA_MS: u64 = 2600;
/// Duração do fade entre telas.
const FADE_MS: u64 = 450;

/// Intuito: o modo detalhado e o console são desvios temporários; ao
/// sair deles precisamos saber de onde viemos para reconstruir o fundo
/// certo. Sem guardar isso, voltar do console poderia cair no login
/// mesmo com a sessão já aberta na área de trabalho — perderíamos o
/// estado que o RF-11 manda preservar.
/// Para onde voltar ao sair do modo detalhado ou do console.
#[derive(Clone, Copy, PartialEq)]
enum Volta {
    Abertura,
    Login,
    Desktop,
}

/// A tela que está no comando agora.
#[derive(Clone, Copy, PartialEq)]
/// A tela que está no comando agora (a "máquina de estados" do kernel).
///
/// Passo a passo do conceito:
/// 1. Só UM modo está ativo por vez — é ele que decide quem recebe as
///    teclas, quem recebe os cliques e o que é desenhado.
/// 2. `Detalhado(Volta)` e `Console(Volta)` carregam de onde vieram,
///    porque são desvios: ao sair, voltamos exatamente para lá.
/// 3. Trocar de modo quase sempre exige preparar o fundo da tela nova
///    e marcar a cena como "suja" (precisando redesenhar); esquecer um
///    dos dois mostra a tela anterior congelada ou um fundo errado.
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
/// Uma tecla junto com o estado de Ctrl/Alt no instante do aperto.
///
/// Por que guardar junto: o driver de teclado atualiza Ctrl/Alt
/// conforme as teclas são apertadas e soltas. Se o laço lesse o estado
/// só depois, um Ctrl+Alt+F2 rápido poderia já ter sido solto e o
/// atalho se perderia. Fotografar as modificadoras junto com a tecla
/// congela a combinação exatamente como ela aconteceu.
struct EventoTecla {
    tecla: Tecla,
    ctrl: bool,
    alt: bool,
}

/// Ponto de entrada do kernel: a primeira instrução nossa que roda.
///
/// Quem chama: o bootloader, com um salto direto (não é uma chamada
/// comum e nunca retorna — daí o `-> !`, "esta função não volta").
/// Entrada: `boot_info`, endereço do contrato `BootInfo` montado pelo
/// bootloader. Saída: nenhuma; efeitos: assume a tela, o teclado, o
/// mouse e roda o laço principal para sempre.
///
/// Passo a passo da chegada (a pilha e o BootInfo):
/// 1. A pilha já veio pronta: o bootloader reservou páginas próprias,
///    alinhou o topo e trocou o registrador de pilha antes do salto.
///    Sem isso, a primeira variável local ou chamada de função
///    escreveria na pilha do firmware, que deixou de ser válida.
/// 2. `#![no_main]` + `#[no_mangle]` + `extern "C"`: não há runtime do
///    Rust nem do sistema para preparar nada; o nome `_start` precisa
///    ficar exatamente assim no binário para o bootloader achá-lo, e a
///    convenção "C" define em qual registrador vem o `boot_info`.
/// 3. Conferimos assinatura e versão do contrato antes de confiar em
///    qualquer campo: se bootloader e kernel discordarem do formato,
///    parar é melhor do que interpretar lixo como endereço de tela.
/// 4. Montamos a `Tela` a partir do framebuffer herdado SEM apagar
///    nada — apagar aqui faria a abertura piscar para preto.
/// 5. Registramos na serial (diário de bordo invisível ao usuário),
///    acordamos o mouse e criamos a entrada unificada teclado+mouse.
/// 6. Retomamos a animação do frame em que o bootloader parou (ver
///    `animacao.rs`: decodificar em silêncio até lá) e guardamos o
///    fundo fixo da abertura para recompor cada frame barato.
/// 7. Criamos login, desktop e console já no início, mesmo sem uso
///    imediato: assim trocar de tela depois é só mudar o modo, sem
///    alocar nem perder o estado de cada tela entre idas e vindas.
/// 8. Entramos no laço principal, que nunca termina: um sistema
///    operacional não "acaba"; ele espera e reage, para sempre.
#[no_mangle]
extern "C" fn _start(boot_info: *const BootInfo) -> ! {
    // SAFETY: o bootloader montou o BootInfo numa página reservada e
    // passou o endereço dele ao saltar para cá; continua válido após a
    // saída dos boot services (memória do carregador).
    let info = unsafe { &*boot_info };
    if info.assinatura != comum::ASSINATURA || info.versao != comum::VERSAO {
        parar();
    }
    // Daqui até o laço: cada linha prepara uma peça que o laço usa.
    // A ordem importa: a entrada precisa das dimensões da tela para
    // limitar o cursor; a animação precisa do estado vindo no BootInfo;
    // o fundo precisa ser desenhado antes de ser guardado.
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

    // =================================================================
    // O laço principal: o coração que bate enquanto o sistema vive.
    //
    // Passo a passo de cada volta:
    // 1. Coletar entrada sem travar: esvaziar a fila do controlador
    //    PS/2 (teclado e mouse dividem o mesmo chip) guardando as
    //    teclas num vetor pequeno. Guardar antes de processar importa:
    //    processar pode trocar de tela, e as teclas restantes já devem
    //    valer para a tela nova, na ordem em que foram apertadas.
    // 2. Consumir clique/soltou pendentes: um clique rápido pode
    //    apertar e soltar dentro do mesmo lote; sem a fila de eventos
    //    do driver, o estado final "solto" esconderia o clique.
    // 3. Tratar primeiro os atalhos globais (Ctrl+Alt+F1/F2), porque
    //    eles valem em qualquer tela gráfica; só depois entregar a
    //    tecla para a tela ativa (Esc, digitação, Enter...).
    // 4. Tratar o mouse conforme a tela: clique no login pode entrar;
    //    no desktop, clicar/arrastar mexe em menu e janela.
    // 5. Desenhar conforme o modo, mas só se a cena estiver "suja"
    //    (algo mudou) ou se um relógio de cena pediu (cursor piscando,
    //    segundo virando). Redesenhar sempre gastaria a máquina à toa
    //    e, em emulação, deixaria o mouse pesado.
    // 6. Esperar alguns milissegundos: sem a pausa, o laço giraria
    //    milhões de vezes por segundo só perguntando "chegou algo?",
    //    esquentando o processador sem benefício.
    // =================================================================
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
            // Atalhos globais antes da tela ativa. O `continue` depois
            // de trocar de modo impede que a mesma tecla (o F1/F2) seja
            // entregue também para a tela nova como se fosse digitação.
            // Voltar do console reconstrói o fundo da tela de destino
            // (login desfocado ou desktop nítido), senão a cena seria
            // composta sobre o fundo preto do console.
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
        // Clique é evento de borda (aconteceu uma vez), diferente de
        // "botão segurado" (estado contínuo, usado no arrasto abaixo).
        // Por isso ele é consumido uma única vez aqui.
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
        // Arrasto da janela: `arrasto` guarda a distância entre o
        // cursor e o canto da janela no instante em que o clique pegou
        // a barra de título. A cada volta, a janela vai para
        // "cursor menos essa distância" — sem guardar a distância, a
        // janela pularia para o cursor ficar no canto dela. Os limites
        // (`clamp`) impedem perder a janela fora da tela ou sob a
        // barra de tarefas; soltar o botão encerra o arrasto.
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
            // Abertura: cada volta desenha UM frame e espera a duração
            // original dele. O fundo guardado é restaurado antes para
            // apagar o frame anterior sem redesenhar os textos; sem
            // restaurar, os frames se acumulariam borrando a logo.
            // Quando o tempo acaba, o passo a passo do fade é:
            // 1. preparar o fundo do login (papel de parede desfocado);
            // 2. compor a cena completa do login no quadro reserva,
            //    já com o cursor no lugar;
            // 3. apresentar essa cena com brilho crescente (fade);
            // 4. só então trocar o modo para Login. Trocar antes
            //    faria o laço redesenhar por cima do fade.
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
/// Confere a senha e, se certa, atravessa para a área de trabalho.
///
/// Entradas: tela, estado do login (que é limpo ao conferir), desktop
/// e o instante atual. Saída: `true` se entrou (o chamador troca o
/// modo), `false` se errou. Efeitos: no acerto, prepara o fundo nítido,
/// abre a janela do relógio, compõe o desktop e faz o fade; no erro,
/// arma a mensagem e o tremor do campo (quem desenha é o login).
///
/// Por que compor a cena inteira ANTES do fade: o fade só muda o
/// brilho da cena já pronta no quadro reserva. Se compuséssemos
/// depois, veríamos o fundo vazio clareando e a janela "pulando" no
/// fim — a transição deixaria de ser suave.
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
/// Decide o que um clique na área de trabalho significa.
///
/// Entradas: posição do clique. Saída: nenhuma; efeitos: abre/fecha
/// menu e janela, alterna minimizar, ou começa um arrasto.
/// Passo a passo da prioridade (a ordem dos testes É a regra):
/// 1. Menu aberto primeiro: ele está por cima; clicar no item abre o
///    programa, clicar fora fecha — e nada embaixo recebe o clique.
/// 2. Botão do lançador alterna o menu.
/// 3. Ícones do programa (barra e área de trabalho) abrem a janela.
/// 4. Botão da janela na barra alterna minimizar/restaurar.
/// 5. Por último, a própria janela: fechar/minimizar/maximizar e,
///    pegando a barra de título, começar o arrasto.
/// Inverter essa ordem quebraria o uso: por exemplo, testar a janela
/// antes do menu faria cliques no menu vazarem para a janela atrás.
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
/// Prepara e guarda o fundo do login (desfocado).
/// Efeito colateral importante: sobrescreve o fundo guardado anterior;
/// por isso cada troca de tela chama a preparação do seu fundo antes
/// de desenhar — o fundo guardado é um só, compartilhado.
fn preparar_fundo_login(tela: &Tela) {
    tela.papel_de_parede(true);
    tela.salvar_fundo();
}

/// Fundo da área de trabalho: papel de parede nítido, guardado.
/// Prepara e guarda o fundo do desktop (nítido). Idem ao login:
/// quem chega prepara o fundo antes de compor a primeira cena.
fn preparar_fundo_desktop(tela: &Tela) {
    tela.papel_de_parede(false);
    tela.salvar_fundo();
}

/// Fade de entrada da cena já composta no quadro reserva: apresenta a
/// mesma cena com brilho crescente, do preto até o normal.
/// Fade de entrada da cena já composta: brilho do preto ao normal.
///
/// Passo a passo:
/// 1. A cena nova já está completa no quadro reserva (quem chamou
///    compôs); aqui não desenhamos nada, só apresentamos.
/// 2. A cada ~16 ms apresentamos a MESMA cena com brilho proporcional
///    ao tempo decorrido (0 no início, 255 no fim de `FADE_MS`).
/// 3. No fim, apresentamos uma vez em brilho cheio para garantir o
///    quadro final exato, sem depender do último passo do laço.
/// Sem o passo 3, um arredondamento poderia deixar a tela um tom
/// abaixo do normal para sempre.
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
/// Desenha o fundo fixo da abertura (preto + título, subtítulo, dica).
///
/// Entradas: tela e animação (de onde vêm centro/tamanho da logo, para
/// os textos alinharem com ela). Efeito: compõe no quadro reserva;
/// quem chama guarda como fundo (`salvar_fundo`) ou apresenta.
/// Os textos são máscaras alpha pré-renderizadas: cada byte diz quanto
/// da cor entra naquele pixel — é o que dá a borda suave da letra.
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
/// Soma a memória do mapa entregue pelo bootloader, em MiB.
///
/// Entrada: o `BootInfo`. Saída: (total utilizável, livre).
/// Passo a passo:
/// 1. O mapa é um vetor de regiões (início, páginas, tipo) montado
///    pelo bootloader; aqui só o lemos, via ponteiro — daí o `unsafe`
///    justificado: a página é do carregador e sobrevive à saída dos
///    boot services. Sem essa garantia, ler seria chute.
/// 2. Somamos páginas dos tipos que representam RAM de verdade,
///    ignorando regiões acima de 4 GiB nesta soma simples.
/// 3. Páginas de 4 KiB: dividir por 256 converte páginas em MiB
///    (256 × 4 KiB = 1 MiB). É só para exibição no modo detalhado;
///    nenhum alocador usa estes números ainda.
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
/// Modo detalhado do kernel (Esc): prova visual de que assumimos.
///
/// Efeito: compõe a tela de mensagens no quadro reserva; quem chama
/// apresenta. Cada linha traz um dado real (tamanho da tela, frame da
/// animação, memória, hora do RTC) — se um dado estiver errado aqui,
/// o contrato com o bootloader ou o driver correspondente quebrou.
/// O texto é montado em `Linha`s (buffer fixo na pilha) porque ainda
/// não há alocador para criar `String`s.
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
/// Dorme o processador para sempre (erro fatal ou pânico).
///
/// `hlt` pausa até a próxima interrupção; como não ligamos
/// interrupções que acordem para trabalho útil, o laço só repete o
/// `hlt`. Sem isso, um laço vazio giraria a 100% de CPU para nada.
/// `unsafe` justificado: é instrução de máquina via `asm!`; declaramos
/// que não toca memória nem pilha (`nomem, nostack`) para o compilador
/// não presumir efeitos que não existem.
fn parar() -> ! {
    loop {
        // SAFETY: `hlt` só pausa até a próxima interrupção.
        unsafe {
            core::arch::asm!("hlt", options(nomem, nostack));
        }
    }
}

#[panic_handler]
/// Último recurso quando algo impossível acontece (`panic!`).
///
/// Sem sistema por baixo, não há para onde "lançar a exceção": registramos
/// na serial (para diagnóstico de fora) e paramos. Não tentamos desenhar
/// na tela porque o pânico pode ter vindo justamente do desenho.
fn panico(_info: &PanicInfo) -> ! {
    drivers::serial::registrar("4UOS kernel: PANICO");
    parar();
}
