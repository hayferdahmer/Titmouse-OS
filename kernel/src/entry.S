.intel_syntax noprefix

.section .text.entry,"ax",@progbits
.p2align 4

.global titmouse_entry
.type titmouse_entry, @function
titmouse_entry:
    /* Preserve Limine's exact incoming RSP before any stack use or prologue. */
    mov rdi, rsp
    cli

    /* Limine's expected SysV entry state is RSP % 16 == 8. */
    mov rax, rsp
    and rax, 0xF
    cmp rax, 8
    jne .Lbad_stack

    /* Test-only fault injection, after the real alignment assertion. */
.if {force_bad_stack}
    jmp .Lbad_stack
.endif

    /* Align RSP to 16 immediately before CALL; kmain then sees RSP % 16 == 8. */
    sub rsp, 8
    cld
    call kmain

    /* kmain is noreturn. A return is fatal but is not a stack-alignment error. */
.Lunexpected_return:
    cli
    hlt
    jmp .Lunexpected_return
.size titmouse_entry, .-titmouse_entry

.global titmouse_bad_stack
.type titmouse_bad_stack, @function
titmouse_bad_stack:
.Lbad_stack:
    /* This path must never use the stack or call Rust. */
    cli
    cld

    /* Force DLAB=0 before touching offset 1: it must select IER, not DLM. */
    mov dx, 0x3FB
    mov al, 0x03
    out dx, al

    mov dx, 0x3F9
    xor al, al
    out dx, al

    mov dx, 0x3FB
    mov al, 0x80
    out dx, al

    mov dx, 0x3F8
    mov al, 0x01
    out dx, al

    mov dx, 0x3F9
    xor al, al
    out dx, al

    mov dx, 0x3FB
    mov al, 0x03
    out dx, al

    mov dx, 0x3FA
    mov al, 0xC7
    out dx, al

    mov dx, 0x3FC
    mov al, 0x0B
    out dx, al

    lea rsi, [rip + .Lbad_stack_message]
.Luart_next:
    lodsb
    test al, al
    jz .Lhalt
    mov bl, al

    /* Bounded THR-empty polling: 1,000,000 iterations per byte. */
    mov ecx, 1000000
.Luart_poll:
    mov dx, 0x3FD
    in al, dx
    test al, 0x20
    jnz .Luart_send
    pause
    dec ecx
    jnz .Luart_poll
    jmp .Lhalt

.Luart_send:
    mov dx, 0x3F8
    mov al, bl
    out dx, al
    jmp .Luart_next

.Lhalt:
    cli
    hlt
    jmp .Lhalt
.size titmouse_bad_stack, .-titmouse_bad_stack

.section .rodata.entry,"a",@progbits
.Lbad_stack_message:
    .asciz "TITMOUSE_ERROR:ENTRY_STACK_ALIGNMENT\r\n"

.section .note.GNU-stack,"",@progbits
