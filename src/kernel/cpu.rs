// Co-authored with local qwen2.5-coder:7b
// Reviewed & fixed: Intel-syntax cr0/cr3, eax/edx rdtsc, and LLVM-safe rbx preservation around cpuid.

use core::arch::asm;

pub fn read_tsc() -> u64 {
    let low: u32;
    let high: u32;
    unsafe {
        asm!(
            "rdtsc",
            out("eax") low,
            out("edx") high,
            options(nomem, nostack, preserves_flags)
        );
    }
    ((high as u64) << 32) | (low as u64)
}

pub fn read_cr0() -> u64 {
    let value: u64;
    unsafe {
        asm!("mov {}, cr0", out(reg) value, options(nomem, nostack, preserves_flags));
    }
    value
}

pub fn read_cr3() -> u64 {
    let value: u64;
    unsafe {
        asm!("mov {}, cr3", out(reg) value, options(nomem, nostack, preserves_flags));
    }
    value
}

pub fn vendor_string() -> [u8; 12] {
    let ebx_val: u32;
    let ecx_val: u32;
    let edx_val: u32;
    unsafe {
        asm!(
            "push rbx",
            "cpuid",
            "mov r8d, ebx",
            "pop rbx",
            out("r8d") ebx_val,
            inout("eax") 0u32 => _,
            out("ecx") ecx_val,
            out("edx") edx_val,
            options(preserves_flags)
        );
    }
    let mut out = [0u8; 12];
    out[0..4].copy_from_slice(&ebx_val.to_le_bytes());
    out[4..8].copy_from_slice(&edx_val.to_le_bytes());
    out[8..12].copy_from_slice(&ecx_val.to_le_bytes());
    out
}

pub fn cpuid_leaf(leaf: u32) -> (u32, u32, u32, u32) {
    let eax_out: u32;
    let ebx_out: u32;
    let ecx_out: u32;
    let edx_out: u32;
    unsafe {
        asm!(
            "push rbx",
            "cpuid",
            "mov r8d, ebx",
            "pop rbx",
            inout("eax") leaf => eax_out,
            out("r8d") ebx_out,
            inout("ecx") 0u32 => ecx_out,
            out("edx") edx_out,
            options(preserves_flags)
        );
    }
    (eax_out, ebx_out, ecx_out, edx_out)
}

/// Returns real logical processor count reported by CPUID leaf 1 (clamped >= 1).
pub fn cpu_logical_cores() -> u32 {
    let (_, ebx, _, _) = cpuid_leaf(1);
    let cnt = (ebx >> 16) & 0xFF;
    if cnt == 0 { 1 } else { cnt }
}

/// Reads real 48-byte CPU Brand String from CPUID leaves 0x80000002..=0x80000004 (trimmed).
pub fn cpu_brand_string() -> ([u8; 48], usize) {
    let mut raw = [0u8; 48];
    let (max_ext, _, _, _) = cpuid_leaf(0x8000_0000);
    if max_ext >= 0x8000_0004 {
        for (i, leaf) in (0x8000_0002..=0x8000_0004).enumerate() {
            let (a, b, c, d) = cpuid_leaf(leaf);
            let base = i * 16;
            raw[base..base + 4].copy_from_slice(&a.to_le_bytes());
            raw[base + 4..base + 8].copy_from_slice(&b.to_le_bytes());
            raw[base + 8..base + 12].copy_from_slice(&c.to_le_bytes());
            raw[base + 12..base + 16].copy_from_slice(&d.to_le_bytes());
        }
        // Trim leading spaces and trailing nulls/spaces
        let mut start = 0usize;
        while start < 48 && (raw[start] == b' ' || raw[start] == 0) {
            start += 1;
        }
        let mut out = [0u8; 48];
        let mut len = 0usize;
        let mut prev_space = false;
        for &ch in &raw[start..] {
            if ch == 0 {
                break;
            }
            if ch >= 32 && ch <= 126 {
                if ch == b' ' {
                    if !prev_space {
                        out[len] = b' ';
                        len += 1;
                        prev_space = true;
                    }
                } else {
                    out[len] = ch;
                    len += 1;
                    prev_space = false;
                }
            }
        }
        while len > 0 && out[len - 1] == b' ' {
            len -= 1;
        }
        if len > 0 {
            return (out, len);
        }
    }
    let v = vendor_string();
    let mut out = [0u8; 48];
    out[..12].copy_from_slice(&v);
    (out, 12)
}
