/* x86-64 ELF layout for Limine protocol base revision 6. */
OUTPUT_FORMAT(elf64-x86-64)
ENTRY(kmain)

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
    .limine_requests : ALIGN(8)
    {
        KEEP(*(.limine_requests_start))
        KEEP(*(.limine_requests))
        KEEP(*(.limine_requests_end))
    } :limine_requests

    . = ALIGN(CONSTANT(MAXPAGESIZE));
    .text :
    {
        *(.text .text.*)
    } :text

    . = ALIGN(CONSTANT(MAXPAGESIZE));
    .rodata :
    {
        *(.rodata .rodata.*)
    } :rodata

    .note.gnu.build-id :
    {
        *(.note.gnu.build-id)
    } :rodata

    . = ALIGN(CONSTANT(MAXPAGESIZE));
    .data :
    {
        *(.data .data.*)
        *(.got .got.*)
    } :data

    /* Keep BSS last in the writable segment. */
    .bss (NOLOAD) :
    {
        *(.bss .bss.*)
        *(COMMON)
    } :data

    /DISCARD/ :
    {
        *(.eh_frame .eh_frame.*)
        *(.note .note.*)
    }
}
