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
 */
ENTRY(_start)

SECTIONS
{
    . = 0x4000000;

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

    .bss : ALIGN(4096)
    {
        *(COMMON)
        *(.bss .bss.*)
    }
}
