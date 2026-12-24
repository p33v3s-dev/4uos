/* Script de ligação do kernel do 4UOS.
 *
 * O kernel é carregado pelo bootloader em endereços FÍSICOS baixos,
 * a partir de 64 MiB (acima da memória legada e das áreas do firmware). Este script diz
 * ao ligador (linker) onde cada pedaço do kernel mora:
 *   .text   o código executável
 *   .rodata os dados só de leitura (textos, assets embutidos)
 *   .data   dados mutáveis com valor inicial
 *   .bss    dados mutáveis que nascem zerados (não ocupam o arquivo)
 * Cada pedaço começa numa página nova (4 KiB), para nas próximas
 * entregas podermos proteger código contra escrita com paginação.
 * O bootloader lê os segmentos PT_LOAD gerados daqui e copia cada um
 * para o endereço físico indicado.
 *
 * Para quem nunca viu um script de ligação: o compilador gera vários
 * arquivos-objeto com pedaços soltos (funções, textos, variáveis), e o
 * LINKER é quem costura tudo num executável só, decidindo o endereço
 * final de cada pedaço. Num programa comum, o sistema operacional
 * carrega o executável onde quer; aqui não há sistema operacional
 * ainda — somos nós. Por isso este script fixa os endereços: o kernel
 * nasce sabendo exatamente onde mora, e o bootloader só copia cada
 * segmento para o endereço combinado e salta para a entrada.
 *
 * Quem lê este arquivo: o linker, na compilação do kernel (o caminho
 * dele é passado em kernel/.cargo/config.toml). Quem depende do
 * resultado: o bootloader, que interpreta os segmentos PT_LOAD do ELF
 * gerado. Mudar endereços aqui muda onde o kernel mora na memória —
 * e o mapa de memória precisa continuar fazendo sentido (nada de
 * colocar o kernel em cima do framebuffer ou do firmware).
 */
/* ENTRY diz qual é a primeira instrução a executar: o símbolo _start
 * do kernel. Esse endereço é gravado no campo e_entry do ELF, e é ele
 * que o bootloader lê e para onde salta. Se o nome aqui não bater com
 * a função de entrada do kernel, o linker avisa (ou gera entrada
 * errada) e o salto cai no lugar errado. */
ENTRY(_start)

SECTIONS
{
    . = 0x4000000;
/* SECTIONS é a lista de pedaços do executável, na ordem em que eles
 * vão morar na memória. O ponto `.` é o "endereço atual" do linker:
 * começa em 0x4000000 (64 MiB) e vai avançando conforme cada seção é
 * colocada. 64 MiB fica acima da memória legada (primeiro MiB, cheio
 * de áreas históricas do PC) e das áreas que o firmware costuma usar
 * no começo da RAM, deixando o kernel numa região limpa e folgada.
 * Como não há paginação ainda, estes são endereços FÍSICOS de verdade:
 * o segmento .text vai morar fisicamente a partir de 64 MiB.
 *
 * Como ler cada bloco abaixo:
 * - `.text : ALIGN(4096) { *(.text .text.*) }` significa: crie a seção
 *   de saída .text, alinhada numa fronteira de página (4096), juntando
 *   as seções .text e .text.* de TODOS os arquivos-objeto (o `*` é o
 *   curinga de "todos os arquivos", e `.text.*` pega as subseções que
 *   o compilador cria por função). Esquecer o `.*` deixaria funções de
 *   fora do executável, com erro de símbolo faltando na ligação.
 * - Alinhar cada seção em página nova "desperdiça" no máximo 4 KiB
 *   entre seções, mas compra o futuro: quando a paginação entrar,
 *   poderemos marcar .text como só-execução e .rodata como só-leitura,
 *   porque proteção de página é por página inteira. Se código e dados
 *   dividissem a mesma página, proteger um protegeria o outro junto.
 * - Não declaramos PHDRS (a tabela de segmentos) de propósito: sem
 *   isso, o linker infere um segmento PT_LOAD por grupo de seções, que
 *   é exatamente o que o bootloader sabe carregar. Declarar PHDRS na
 *   mão seria mais uma coisa para manter em sincronia, sem ganho agora.
 * - Seções que o compilador gerar e não aparecerem aqui (ex.: tabelas
 *   de desenrolamento) são colocadas pelo linker por conta própria
 *   ("seções órfãs"), depois das nossas. Se um dia algo estranho
 *   aparecer no ELF, é aqui que a gente passa a nomeá-lo explicitamente.
 */
    .text : ALIGN(4096)
    {
        *(.text .text.*)
    }

    .rodata : ALIGN(4096)
    {
        *(.rodata .rodata.*)
    }

    .data : ALIGN(4096)
    {
        *(.data .data.*)
    }

    /* .bss é a seção das variáveis que nascem zeradas. Ela NÃO ocupa
     * bytes no arquivo ELF (o segmento declara p_memsz maior que
     * p_filesz), e quem carrega — o bootloader — zera essa memória.
     * COMMON é o nome histórico das variáveis globais não inicializadas
     * que o compilador pode gerar; entra aqui para nascer zerado junto.
     * Se .bss fosse tratada como seção comum de arquivo, o KERNEL.ELF
     * carregaria megabytes de zeros à toa. */
    .bss : ALIGN(4096)
    {
        *(COMMON)
        *(.bss .bss.*)
    }
}
