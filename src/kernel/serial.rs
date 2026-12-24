// Co-authored with local qwen2.5-coder:7b
// Reviewed & fixed: added core::arch::asm import, proper DLAB init, and bounded spin to prevent hangs when COM1 is disabled.

use core::arch::asm;

const COM1: u16 = 0x3F8;

#[inline(always)]
unsafe fn inb(port: u16) -> u8 {
    let ret: u8;
    asm!("in al, dx", in("dx") port, out("al") ret, options(nostack, preserves_flags));
    ret
}

#[inline(always)]
unsafe fn outb(port: u16, value: u8) {
    asm!("out dx, al", in("dx") port, in("al") value, options(nostack, preserves_flags));
}

pub fn init() {
    unsafe {
        outb(COM1 + 1, 0x00); // Disable interrupts
        outb(COM1 + 3, 0x80); // Enable DLAB
        outb(COM1, 0x03);     // 38400 baud divisor low
        outb(COM1 + 1, 0x00); // divisor high
        outb(COM1 + 3, 0x03); // 8N1
        outb(COM1 + 2, 0xC7); // Enable FIFO
        outb(COM1 + 4, 0x0B); // IRQs enabled, RTS/DSR set
    }
}

pub fn write_byte(b: u8) {
    unsafe {
        for _ in 0..8_192 {
            if (inb(COM1 + 5) & 0x20) != 0 {
                outb(COM1, b);
                return;
            }
        }
    }
}

pub fn write_str(s: &str) {
    for b in s.bytes() {
        if b == b'\n' {
            write_byte(b'\r');
        }
        write_byte(b);
    }
}
