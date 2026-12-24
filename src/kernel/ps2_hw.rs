// Bare-metal i8042 PS/2 Auxiliary Mouse Hardware Driver (I/O Ports 0x60 / 0x64)
// Strictly checks status bit 0x21 (OBF=1 && AUX=1) before reading 0x60 so keyboard bytes are never stolen.

use crate::kernel::ps2_mouse::{decode_packet, MousePacket};
use core::arch::asm;

#[inline(always)]
unsafe fn inb(port: u16) -> u8 {
    let v: u8;
    asm!("in al, dx", out("al") v, in("dx") port, options(nomem, nostack, preserves_flags));
    v
}

#[inline(always)]
unsafe fn outb(port: u16, val: u8) {
    asm!("out dx, al", in("dx") port, in("al") val, options(nomem, nostack, preserves_flags));
}

fn wait_write() -> bool {
    for _ in 0..50_000 {
        if unsafe { (inb(0x64) & 0x02) == 0 } {
            return true;
        }
    }
    false
}

fn wait_read() -> bool {
    for _ in 0..50_000 {
        if unsafe { (inb(0x64) & 0x01) != 0 } {
            return true;
        }
    }
    false
}

fn write_mouse(cmd: u8) {
    if !wait_write() {
        return;
    }
    unsafe { outb(0x64, 0xD4); }
    if !wait_write() {
        return;
    }
    unsafe { outb(0x60, cmd); }
    if wait_read() {
        unsafe { let _ = inb(0x60); } // consume ACK (0xFA)
    }
}

pub struct Ps2MouseDriver {
    buf: [u8; 3],
    cycle: usize,
    pub packets_seen: u32,
}

impl Ps2MouseDriver {
    pub const fn new() -> Self {
        Self {
            buf: [0; 3],
            cycle: 0,
            packets_seen: 0,
        }
    }

    /// Initializes the i8042 Auxiliary PS/2 Mouse port for polled operation.
    pub fn init(&mut self) {
        // 1. Enable auxiliary (mouse) port on i8042 controller
        if wait_write() {
            unsafe { outb(0x64, 0xA8); }
        }
        // 2. Read Compaq status byte, enable mouse clock (clear bit 5), disable mouse IRQ12 (clear bit 1)
        if wait_write() {
            unsafe { outb(0x64, 0x20); }
        }
        if wait_read() {
            let mut st = unsafe { inb(0x60) };
            st |= 0x01;  // KEEP Keyboard IRQ1 enabled for UEFI con_in!
            st &= !0x10; // KEEP Keyboard clock enabled!
            st &= !0x20; // enable mouse clock
            st &= !0x02; // polled mode for mouse (do not fire IRQ12 into UEFI)
            if wait_write() {
                unsafe { outb(0x64, 0x60); }
            }
            if wait_write() {
                unsafe { outb(0x60, st); }
            }
        }
        // 3. Set defaults (0xF6) and Enable Data Reporting (0xF4)
        write_mouse(0xF6);
        write_mouse(0xF4);
        self.cycle = 0;
    }

    /// Disables mouse data reporting when leaving GUI so mouse bytes never stall keyboard IRQ1.
    pub fn disable(&mut self) {
        write_mouse(0xF5);
        // Drain any leftover AUX-only bytes (never touch keyboard bytes)
        for _ in 0..32 {
            let st = unsafe { inb(0x64) };
            if (st & 0x21) == 0x21 {
                unsafe { let _ = inb(0x60); }
            } else {
                break;
            }
        }
    }

    /// Non-blocking poll: reads ONLY AUX mouse bytes (status & 0x21 == 0x21).
    pub fn poll(&mut self) -> Option<MousePacket> {
        for _ in 0..12 {
            let st = unsafe { inb(0x64) };
            if (st & 0x21) != 0x21 {
                return None;
            }
            let b = unsafe { inb(0x60) };
            if self.cycle == 0 && (b & 0x08) == 0 {
                continue; // wait for sync bit 3
            }
            self.buf[self.cycle] = b;
            self.cycle += 1;
            if self.cycle == 3 {
                self.cycle = 0;
                self.packets_seen = self.packets_seen.wrapping_add(1);
                return decode_packet(self.buf[0], self.buf[1], self.buf[2]);
            }
        }
        None
    }
}
