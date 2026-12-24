#![allow(dead_code)]
// Real Windows/ReactOS PE32 (32-bit .SYS/.DLL/.EXE) & PE32+ (64-bit) Section RVA & Import Table Parser

#[derive(Copy, Clone)]
pub struct PeImportSummary {
    pub is_64: bool,
    pub machine: u16,
    pub subsystem: u16,
    pub sections: u16,
    pub entry_rva: u32,
    pub dll_count: usize,
    pub sym_count: usize,
    pub dlls: [[u8; 20]; 4],
    pub dll_lens: [usize; 4],
    pub syms: [[u8; 26]; 6],
    pub sym_lens: [usize; 6],
}

impl PeImportSummary {
    pub const fn empty() -> Self {
        Self {
            is_64: false,
            machine: 0,
            subsystem: 0,
            sections: 0,
            entry_rva: 0,
            dll_count: 0,
            sym_count: 0,
            dlls: [[0u8; 20]; 4],
            dll_lens: [0; 4],
            syms: [[0u8; 26]; 6],
            sym_lens: [0; 6],
        }
    }
    pub fn dll_str(&self, i: usize) -> &str {
        if i >= 4 { return ""; }
        core::str::from_utf8(&self.dlls[i][..self.dll_lens[i]]).unwrap_or("")
    }
    pub fn sym_str(&self, i: usize) -> &str {
        if i >= 6 { return ""; }
        core::str::from_utf8(&self.syms[i][..self.sym_lens[i]]).unwrap_or("")
    }
}

fn rd16(b: &[u8], o: usize) -> Option<u16> {
    if o + 2 <= b.len() { Some(u16::from_le_bytes([b[o], b[o + 1]])) } else { None }
}

fn rd32(b: &[u8], o: usize) -> Option<u32> {
    if o + 4 <= b.len() { Some(u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])) } else { None }
}

fn rd64(b: &[u8], o: usize) -> Option<u64> {
    if o + 8 <= b.len() {
        Some(u64::from_le_bytes([
            b[o], b[o + 1], b[o + 2], b[o + 3], b[o + 4], b[o + 5], b[o + 6], b[o + 7],
        ]))
    } else {
        None
    }
}

pub fn rva_to_offset(pe: &[u8], rva: u32) -> Option<usize> {
    if pe.len() < 64 || &pe[0..2] != b"MZ" {
        return None;
    }
    let pe_off = rd32(pe, 60)? as usize;
    if pe_off + 24 > pe.len() || &pe[pe_off..pe_off + 4] != b"PE\0\0" {
        return None;
    }
    let nsec = rd16(pe, pe_off + 6)? as usize;
    let opt_sz = rd16(pe, pe_off + 20)? as usize;
    let sec_base = pe_off + 24 + opt_sz;
    for i in 0..nsec.min(24) {
        let so = sec_base + i * 40;
        let vsz = rd32(pe, so + 8)?;
        let va = rd32(pe, so + 12)?;
        let rsz = rd32(pe, so + 16)?;
        let rptr = rd32(pe, so + 20)?;
        let span = vsz.max(rsz);
        if rva >= va && rva < va.saturating_add(span) {
            let off = (rptr as usize).saturating_add((rva - va) as usize);
            if off < pe.len() {
                return Some(off);
            }
        }
    }
    if (rva as usize) < pe.len() {
        Some(rva as usize)
    } else {
        None
    }
}

pub fn parse_pe_imports_real(pe: &[u8]) -> Option<PeImportSummary> {
    if pe.len() < 64 || &pe[0..2] != b"MZ" {
        return None;
    }
    let pe_off = rd32(pe, 60)? as usize;
    if pe_off + 24 > pe.len() || &pe[pe_off..pe_off + 4] != b"PE\0\0" {
        return None;
    }
    let mut out = PeImportSummary::empty();
    out.machine = rd16(pe, pe_off + 4)?;
    out.sections = rd16(pe, pe_off + 6)?;
    let opt = pe_off + 24;
    let magic = rd16(pe, opt)?;
    out.is_64 = magic == 0x020B;
    out.entry_rva = rd32(pe, opt + 16).unwrap_or(0);
    out.subsystem = rd16(pe, opt + 68).unwrap_or(0);

    let imp_dir_off = if out.is_64 { opt + 120 } else if magic == 0x010B { opt + 104 } else { return Some(out); };
    let imp_rva = rd32(pe, imp_dir_off).unwrap_or(0);
    if imp_rva == 0 {
        return Some(out);
    }
    let mut desc_off = match rva_to_offset(pe, imp_rva) {
        Some(o) => o,
        None => return Some(out),
    };

    for _ in 0..8usize {
        if desc_off + 20 > pe.len() {
            break;
        }
        let orig_thunk = rd32(pe, desc_off).unwrap_or(0);
        let name_rva = rd32(pe, desc_off + 12).unwrap_or(0);
        let first_thunk = rd32(pe, desc_off + 16).unwrap_or(0);
        if name_rva == 0 && first_thunk == 0 {
            break;
        }
        if let Some(mut noff) = rva_to_offset(pe, name_rva) {
            if out.dll_count < 4 {
                let di = out.dll_count;
                let mut l = 0usize;
                while noff < pe.len() && pe[noff] != 0 && l < 19 {
                    if pe[noff] >= 32 && pe[noff] <= 126 {
                        out.dlls[di][l] = pe[noff];
                        l += 1;
                    }
                    noff += 1;
                }
                if l > 0 {
                    out.dll_lens[di] = l;
                    out.dll_count += 1;
                }
            }
        }
        let thunk_rva = if orig_thunk != 0 { orig_thunk } else { first_thunk };
        if let Some(mut toff) = rva_to_offset(pe, thunk_rva) {
            for _ in 0..12usize {
                if out.sym_count >= 6 {
                    break;
                }
                let hint_rva = if out.is_64 {
                    let v = match rd64(pe, toff) { Some(x) => x, None => break };
                    toff += 8;
                    if v == 0 { break; }
                    if (v & (1u64 << 63)) != 0 { continue; }
                    (v & 0x7FFF_FFFF) as u32
                } else {
                    let v = match rd32(pe, toff) { Some(x) => x, None => break };
                    toff += 4;
                    if v == 0 { break; }
                    if (v & 0x8000_0000) != 0 { continue; }
                    v & 0x7FFF_FFFF
                };
                if let Some(hoff) = rva_to_offset(pe, hint_rva) {
                    let mut snoff = hoff + 2;
                    let si = out.sym_count;
                    let mut sl = 0usize;
                    while snoff < pe.len() && pe[snoff] != 0 && sl < 25 {
                        if pe[snoff] >= 32 && pe[snoff] <= 126 {
                            out.syms[si][sl] = pe[snoff];
                            sl += 1;
                        }
                        snoff += 1;
                    }
                    if sl > 0 {
                        out.sym_lens[si] = sl;
                        out.sym_count += 1;
                    }
                }
            }
        }
        desc_off += 20;
    }
    Some(out)
}
