/* x86-64 ELF layout for Limine protocol base revision 6. */
OUTPUT_FORMAT(elf64-x86-64)
ENTRY(titmouse_entry)

PHDRS
{
    limine_requests PT_LOAD FLAGS(0x06); /* R | W: Limine patches request fields. */
    text            PT_LOAD FLAGS(0x05); /* R | X */
    rodata          PT_LOAD FLAGS(0x04); /* R */
    data            PT_LOAD FLAGS(0x06); /* R | W */
}

SECTIONS
{
    /* Limine requires executable segments in the higher half. */
    . = 0xffffffff80000000;

    /* Keep delimiters and requests in protocol-defined order and a writable
       load segment. The bootloader updates Base Revision and response fields. */
    __kernel_image_start = .;

    .limine_requests :
    {
        KEEP(*(.limine_requests_start))
        KEEP(*(.limine_requests))
        KEEP(*(.limine_requests_end))
    } :limine_requests
    __limine_requests_start = ADDR(.limine_requests);
    __limine_requests_end = ADDR(.limine_requests) + SIZEOF(.limine_requests);

    . = ALIGN(CONSTANT(MAXPAGESIZE));
    .text :
    {
        *(.text .text.*)
    } :text
    __kernel_text_start = ADDR(.text);
    __kernel_text_end = ADDR(.text) + SIZEOF(.text);

    . = ALIGN(CONSTANT(MAXPAGESIZE));
    .rodata :
    {
        *(.rodata .rodata.*)
    } :rodata
    __kernel_rodata_start = ADDR(.rodata);

    .note.gnu.build-id :
    {
        *(.note.gnu.build-id)
    } :rodata
    __kernel_rodata_end = .;

    . = ALIGN(CONSTANT(MAXPAGESIZE));
    .data :
    {
        *(.data .data.*)
        *(.got .got.*)
    } :data
    __kernel_data_start = ADDR(.data);
    __kernel_data_end = ADDR(.data) + SIZEOF(.data);

    /* Give BSS a page-aligned start for explicit section mapping. */
    . = ALIGN(CONSTANT(MAXPAGESIZE));
    .bss (NOLOAD) :
    {
        *(.bss .bss.*)
        *(COMMON)
    } :data
    __kernel_bss_start = ADDR(.bss);
    __kernel_bss_end = ADDR(.bss) + SIZEOF(.bss);
    __kernel_writable_end = .;
    __kernel_image_end = .;

    /DISCARD/ :
    {
        *(.eh_frame .eh_frame.*)
        *(.note .note.*)
    }
}
