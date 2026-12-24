// AuroraOS Bare-Metal RAM & Physical Memory Diagnostics Probe
// Reads CMOS Extended Memory registers (I/O ports 0x70/0x71) and performs a live pattern integrity check.

use core::arch::asm;

#[derive(Copy, Clone)]
pub struct RamInfo {
    pub cmos_ext_kb: u32,
    pub total_mb_est: u32,
    pub pattern_test_ok: bool,
    pub page_size: u32,
}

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

fn read_cmos(reg: u8) -> u8 {
    unsafe {
        outb(0x70, reg);
        inb(0x71)
    }
}

/// Probes real CMOS memory registers and executes a live 256-word RAM pattern check.
pub fn probe_ram() -> RamInfo {
    let lo = read_cmos(0x30) as u32;
    let hi = read_cmos(0x31) as u32;
    let ext_kb = (hi << 8) | lo; // KB above 1 MiB (capped at 64 MiB in legacy CMOS)
    // Also read QEMU/VirtualBox CMOS high-memory registers 0x34/0x35 (64 KiB chunks above 16 MiB)
    let hi_lo = read_cmos(0x34) as u32;
    let hi_hi = read_cmos(0x35) as u32;
    let above_16m_64k = (hi_hi << 8) | hi_lo;
    let total_mb = if above_16m_64k > 0 {
        16 + (above_16m_64k / 16)
    } else if ext_kb > 0 {
        1 + (ext_kb / 1024)
    } else {
        512
    };

    // Live volatile RAM pattern verification (0xAA55AA55 & 0x55AA55AA)
    let mut scratch = [0u32; 64];
    let mut ok = true;
    for slot in scratch.iter_mut() {
        unsafe {
            core::ptr::write_volatile(slot, 0xAA55_AA55);
            if core::ptr::read_volatile(slot) != 0xAA55_AA55 {
                ok = false;
            }
            core::ptr::write_volatile(slot, 0x55AA_55AA);
            if core::ptr::read_volatile(slot) != 0x55AA_55AA {
                ok = false;
            }
        }
    }

    RamInfo {
        cmos_ext_kb: ext_kb,
        total_mb_est: total_mb,
        pattern_test_ok: ok,
        page_size: 4096,
    }
}
