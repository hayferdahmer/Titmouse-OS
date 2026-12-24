.intel_syntax noprefix

.section .text
.code64

/* Entry stubs normalize vector/error-code state before the common trap ABI. */

.macro ISR_NOERR name, vector
    .global \name
    .type \name, @function
\name:
    push 0
    push \vector
    jmp titmouse_common_trap_entry
    .size \name, .-\name
.endm

.macro ISR_ERR name, vector
    .global \name
    .type \name, @function
\name:
    /* Hardware exception already placed its error code on the stack. */
    push \vector
    jmp titmouse_common_trap_entry
    .size \name, .-\name
.endm

ISR_NOERR titmouse_isr_0, 0
ISR_NOERR titmouse_isr_1, 1
ISR_NOERR titmouse_isr_2, 2
ISR_NOERR titmouse_isr_3, 3
ISR_NOERR titmouse_isr_4, 4
ISR_NOERR titmouse_isr_5, 5
ISR_NOERR titmouse_isr_6, 6
ISR_NOERR titmouse_isr_7, 7
ISR_ERR   titmouse_isr_8, 8
ISR_NOERR titmouse_isr_9, 9
ISR_ERR   titmouse_isr_10, 10
ISR_ERR   titmouse_isr_11, 11
ISR_ERR   titmouse_isr_12, 12
ISR_ERR   titmouse_isr_13, 13
ISR_ERR   titmouse_isr_14, 14
ISR_NOERR titmouse_isr_15, 15
ISR_NOERR titmouse_isr_16, 16
ISR_ERR   titmouse_isr_17, 17

/* #MC is model-specific: never parse its raw frame as the common TrapFrame. */
.global titmouse_isr_18
.type titmouse_isr_18, @function
titmouse_isr_18:
    cli
.Lmachine_check_halt:
    hlt
    jmp .Lmachine_check_halt
.size titmouse_isr_18, .-titmouse_isr_18

ISR_NOERR titmouse_isr_19, 19
ISR_NOERR titmouse_isr_20, 20
/* #CP is possible only with CET active and then carries its error code. */
ISR_ERR   titmouse_isr_21, 21
ISR_NOERR titmouse_isr_22, 22
ISR_NOERR titmouse_isr_23, 23
ISR_NOERR titmouse_isr_24, 24
ISR_NOERR titmouse_isr_25, 25
ISR_NOERR titmouse_isr_26, 26
ISR_NOERR titmouse_isr_27, 27
ISR_NOERR titmouse_isr_28, 28
/* AMD #VC/#SX are not enabled by this kernel baseline; retain their architectural error slot. */
ISR_ERR   titmouse_isr_29, 29
ISR_ERR   titmouse_isr_30, 30
ISR_NOERR titmouse_isr_31, 31

/* Test-only vector-8 route: INT 8 has no hardware error-code qword. */
ISR_NOERR titmouse_isr_8_noerr, 8

/* All vectors 32..255 are populated with this bounded unexpected-vector path. */
.global titmouse_isr_unexpected
.type titmouse_isr_unexpected, @function
titmouse_isr_unexpected:
    push 0
    push 0xffff
    jmp titmouse_common_trap_entry
.size titmouse_isr_unexpected, .-titmouse_isr_unexpected

.global titmouse_common_trap_entry
.type titmouse_common_trap_entry, @function
titmouse_common_trap_entry:
    /* Save every GPR except RSP; stack layout matches TrapFrame exactly. */
    push rax
    push rbx
    push rcx
    push rdx
    push rbp
    push rsi
    push rdi
    push r8
    push r9
    push r10
    push r11
    push r12
    push r13
    push r14
    push r15

    /* Hardware frame + normalized vector/error slot + 15 GPRs yields RSP%16=0. */
    cld
    xor esi, esi
    cmp qword ptr [rsp + 120], 14
    jne .Lno_page_fault_cr2
    /* Capture CR2 before entering Rust or touching any fault-prone diagnostic path. */
    mov rsi, cr2
.Lno_page_fault_cr2:
    mov rdi, rsp
    call titmouse_trap_dispatch

    /* A returning handler resumes the interrupted context through IRETQ. */
    pop r15
    pop r14
    pop r13
    pop r12
    pop r11
    pop r10
    pop r9
    pop r8
    pop rdi
    pop rsi
    pop rbp
    pop rdx
    pop rcx
    pop rbx
    pop rax
    add rsp, 16                 /* discard normalized vector + error_code */
    iretq
.size titmouse_common_trap_entry, .-titmouse_common_trap_entry
