# Projeto 1 — 4UOS, sistema operacional do zero

## Etapa 2 — Pesquisa com evidências

Data: 23 de dezembro de 2026.

| Pergunta | Evidência / fonte | Conclusão |
|---|---|---|
| O que já existe para aprender? | O xv6 do MIT é um sistema operacional de ensino, pequeno o bastante para ser estudado inteiro, com livro comentando o código-fonte. | Usar xv6 e OSDev Wiki como referência de estudo e comparação — sem copiar o código; o nosso sistema é escrito do zero. |
| BIOS ou UEFI? | UEFI é o firmware dos computadores atuais; não garante modo texto, e sim framebuffer gráfico via GOP (Graphics Output Protocol), que continua utilizável depois de sair dos boot services. | **UEFI x86-64**: é o caminho do hardware real de hoje e já entrega o framebuffer para a logo animada, o login e as janelas. |
| Bootloader próprio ou pronto (GRUB/Limine)? | Bootloaders prontos aceleram o início, mas escondem justamente a parte que o criador quer entender nos mínimos detalhes; bootloader e kernel ficarão no mesmo repositório. | **Bootloader UEFI próprio**, pequeno e didático: localiza o kernel, obtém framebuffer e mapa de memória, sai dos boot services e entrega o controle ao kernel. |
| Linguagem? | Decisão do criador (23/12/2026): tudo em Rust, para ser o mais seguro. Rust tem alvo UEFI oficial (`x86_64-unknown-uefi`, tier 2) e alvo bare-metal para kernel (`x86_64-unknown-none`, sem `std`); a crate `uefi` oferece interface segura com os serviços do firmware. | **Tudo em Rust `no_std`** — bootloader, kernel, drivers e programas. Assembly só dentro do próprio Rust (`core::arch::asm`/`global_asm!`), nos pontos em que o hardware exige (instruções privilegiadas, entrada de interrupção, troca de contexto), sempre isolado em módulos pequenos e documentados. Regra do projeto: `unsafe` mínimo, justificado e comentado; o resto é Rust seguro, com o compilador barrando erros de memória. |
| Como testar sem quebrar nada? | QEMU emula um PC completo; com firmware OVMF ele boota em modo UEFI. A VM do agente não tem `/dev/kvm`, então a emulação é por software (mais lenta, suficiente para um kernel pequeno). | **QEMU + OVMF** como bancada oficial; hardware real só muito depois, com imagem separada. |
| Ferramentas na VM hoje? | Verificado em 23/12/2026: x86_64, 4 vCPUs, 7,8 GiB RAM, 148 GB livres; Clang/GCC/ld.lld presentes; Rust (rustc/cargo/rustup), QEMU, OVMF, xorriso e mtools ausentes. | Viável. Instalar Rust via rustup (com os alvos UEFI e bare-metal), QEMU+OVMF e utilitários de imagem FAT é uma etapa de preparação a aprovar antes da implementação. |
| Teclado, mouse e relógio? | Em emulador e hardware clássico, teclado/mouse PS/2 e RTC (relógio de hardware) são simples e bem documentados; O modo detalhado usa **Esc** (Ctrl+Alt+Del reinicia ou entra na BIOS, decisão do criador): no bootloader, basta ler o teclado pelo Simple Text Input do UEFI; modificadoras só importam depois, para Ctrl+Alt+F1/F2. | Começar com **PS/2 + RTC + temporizador**; USB fica para depois. |
| Licença e marca estão livres? | Código próprio pode usar BSD 2-Clause, como o repositório oficial; visual inspirado em Windows/KDE não pode copiar artes, ícones ou marcas da Microsoft/KDE. | Decisão do criador (23/12/2026): **licença BSD 2-Clause** para o código próprio, a mesma do repositório oficial, com o copyright e a chave de identificação apenas na LICENSE; identidade visual própria do P33V3S. |
| Quais são os riscos? | Framebuffer sem aceleração (desenho por software), firmware UEFI com particularidades, emulação lenta sem KVM, e o tamanho natural do projeto (login, janelas e programas exigem memória, processos e sistema de arquivos). | Mitigação: entregas pequenas e verificáveis, cada peça documentada e testada no QEMU antes de avançar; nada de hardware real no início. |

## Fontes consultadas

- OSDev Wiki — Bare Bones e GOP: https://wiki.osdev.org/index.php?title=Bare_Bones&oldid=28931 · https://wiki.osdev.org/index.php?title=GOP&oldid=30351
- MIT xv6: https://pdos.csail.mit.edu/6.828/2012/xv6.html
- TianoCore OVMF no QEMU: https://www.tianocore.org/tianocore-wiki.github.io/development/tutorials-howto/how_to_run_ovmf.html
- Rust — alvo UEFI: https://doc.rust-lang.org/1.76.0/rustc/platform-support/unknown-uefi.html
- Rust UEFI Book (crate `uefi`): https://rust-osdev.github.io/uefi-rs/print.html
- OSDev Wiki — Rust Bare Bones (UEFI): https://wiki.osdev.org/Rust_Bare_Bones_(UEFI)

## Conclusão da etapa 2

O projeto é viável na nossa VM, com esta direção técnica inicial: **x86-64, UEFI, bootloader próprio, kernel em Rust `no_std`, framebuffer GOP, QEMU + OVMF para testes, PS/2 e RTC para entrada e relógio**. As decisões finais de arquitetura são registradas nas etapas 4–6 (projeto conceitual, lógico e físico), com ADRs.
