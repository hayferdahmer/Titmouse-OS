//! Minimal polling UART driver for early x86-64 diagnostics.
//! No allocation, locks, interrupts, or formatting dependencies.

const COM1: u16 = 0x3f8;
const DATA: u16 = COM1;
const INTERRUPT_ENABLE: u16 = COM1 + 1;
const FIFO_CONTROL: u16 = COM1 + 2;
const LINE_CONTROL: u16 = COM1 + 3;
const MODEM_CONTROL: u16 = COM1 + 4;
const LINE_STATUS: u16 = COM1 + 5;
// Keep synchronized with the stackless polling loop in entry.S and xtask's disassembly check.\nconst UART_TIMEOUT_ITERATIONS: usize = 1_000_000;

#[inline]
unsafe fn outb(port: u16, value: u8) {
    // SAFETY: Caller is executing in ring 0 on x86-64 and selects a UART port.
    unsafe {
        core::arch::asm!(
            "out dx, al",
            in("dx") port,
            in("al") value,
            options(nomem, nostack, preserves_flags)
        );
    }
}

#[inline]
unsafe fn inb(port: u16) -> u8 {
    let value: u8;
    // SAFETY: Caller is executing in ring 0 on x86-64 and selects a UART port.
    unsafe {
        core::arch::asm!(
            "in al, dx",
            in("dx") port,
            out("al") value,
            options(nomem, nostack, preserves_flags)
        );
    }
    value
}

/// Configure COM1 for 115200 baud, 8 data bits, no parity, one stop bit.
pub fn init() {
    // SAFETY: COM1 is the conventional PC serial port; this runs during early
    // single-core boot before the kernel enables interrupts or concurrency.
    unsafe {
        // Limine does not define the incoming DLAB state. Force DLAB=0 before
        // writing offset 1 so the first zero disables IER rather than changing DLM.
        outb(LINE_CONTROL, 0x03);
        outb(INTERRUPT_ENABLE, 0x00);
        outb(LINE_CONTROL, 0x80); // Enable divisor latch.
        outb(DATA, 0x01); // Divisor low: 115200 baud at 1.8432 MHz.
        outb(INTERRUPT_ENABLE, 0x00); // Divisor high.
        outb(LINE_CONTROL, 0x03); // 8N1, disable divisor latch.
        outb(FIFO_CONTROL, 0xc7); // Enable FIFO, clear queues, 14-byte threshold.
        outb(MODEM_CONTROL, 0x0b); // DTR, RTS, OUT2.
    }
}

pub fn write_byte(byte: u8) {
    // Bound the poll so a missing or misconfigured UART cannot hang boot.
    for _ in 0..UART_TIMEOUT_ITERATIONS {
        // SAFETY: Reading COM1 line status is a privileged port-I/O operation.
        if unsafe { inb(LINE_STATUS) } & 0x20 != 0 {
            // SAFETY: COM1 transmit register is selected.
            unsafe { outb(DATA, byte) };
            return;
        }
        core::hint::spin_loop();
    }
}

pub fn write_str(message: &str) {
    for byte in message.bytes() {
        if byte == b'\n' {
            write_byte(b'\r');
        }
        write_byte(byte);
    }
}

/// Write an unsigned integer in decimal without allocation.
pub fn write_u64(mut value: u64) {
    let mut buffer = [0u8; 20];
    let mut cursor = buffer.len();

    if value == 0 {
        write_byte(b'0');
        return;
    }

    while value != 0 {
        cursor -= 1;
        buffer[cursor] = b'0' + (value % 10) as u8;
        value /= 10;
    }

    for byte in &buffer[cursor..] {
        write_byte(*byte);
    }
}
