// Bare-Metal x86 PIT Channel 2 PC Speaker Driver (I/O Ports 0x43, 0x42, 0x61)

use core::arch::asm;

#[inline(always)]
unsafe fn outb(port: u16, val: u8) {
    asm!("out dx, al", in("dx") port, in("al") val, options(nomem, nostack, preserves_flags));
}

#[inline(always)]
unsafe fn inb(port: u16) -> u8 {
    let v: u8;
    asm!("in al, dx", out("al") v, in("dx") port, options(nomem, nostack, preserves_flags));
    v
}

/// Emits a short clean hardware tone at `freq_hz` (clamped 100..=4000 Hz).
pub fn play_tone_start(freq_hz: u32) {
    let f = freq_hz.clamp(100, 4000);
    let div = (1_193_180u32 / f) as u16;
    unsafe {
        outb(0x43, 0xB6); // PIT Ch2, lobyte/hibyte, square wave
        outb(0x42, (div & 0xFF) as u8);
        outb(0x42, (div >> 8) as u8);
        let tmp = inb(0x61);
        if (tmp & 3) != 3 {
            outb(0x61, tmp | 3);
        }
    }
}

pub fn stop_tone() {
    unsafe {
        let tmp = inb(0x61) & 0xFC;
        outb(0x61, tmp);
    }
}
