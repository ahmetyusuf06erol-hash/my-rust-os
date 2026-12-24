// Co-authored with local qwen2.5-coder:7b
// Reviewed & corrected to exact Microsoft PE/COFF spec offsets with panic-free bounds checks.

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum PeArch {
    X86,
    X64,
}

#[derive(Copy, Clone)]
pub struct PeInfo {
    pub arch: PeArch,
    pub machine: u16,
    pub sections: u16,
    pub entry_point: u32,
    pub image_base: u64,
    pub subsystem: u16,
}

fn read_u16(bytes: &[u8], off: usize) -> Result<u16, &'static str> {
    let end = off.checked_add(2).ok_or("Offset overflow")?;
    let s = bytes.get(off..end).ok_or("Unexpected EOF reading u16")?;
    Ok(u16::from_le_bytes([s[0], s[1]]))
}

fn read_u32(bytes: &[u8], off: usize) -> Result<u32, &'static str> {
    let end = off.checked_add(4).ok_or("Offset overflow")?;
    let s = bytes.get(off..end).ok_or("Unexpected EOF reading u32")?;
    Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn read_u64(bytes: &[u8], off: usize) -> Result<u64, &'static str> {
    let end = off.checked_add(8).ok_or("Offset overflow")?;
    let s = bytes.get(off..end).ok_or("Unexpected EOF reading u64")?;
    Ok(u64::from_le_bytes([
        s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7],
    ]))
}

pub fn parse_pe(bytes: &[u8]) -> Result<PeInfo, &'static str> {
    if bytes.len() < 64 {
        return Err("DOS header too short");
    }
    if bytes[0] != 0x4D || bytes[1] != 0x5A {
        return Err("Invalid MZ signature");
    }

    let pe_off = read_u32(bytes, 0x3C)? as usize;
    let sig = bytes
        .get(pe_off..pe_off.checked_add(4).ok_or("Offset overflow")?)
        .ok_or("Invalid e_lfanew offset")?;
    if sig != [0x50, 0x45, 0x00, 0x00] {
        return Err("Invalid PE\\0\\0 signature");
    }

    // COFF File Header starts at pe_off + 4 (20 bytes)
    let coff = pe_off + 4;
    let machine = read_u16(bytes, coff)?;
    let sections = read_u16(bytes, coff + 2)?;

    // Optional Header starts at pe_off + 24
    let opt = pe_off + 24;
    let magic = read_u16(bytes, opt)?;

    let (arch, entry_point, image_base, subsystem) = match magic {
        0x010B => {
            // PE32 (32-bit Windows .exe)
            let ep = read_u32(bytes, opt + 16)?;
            let base = read_u32(bytes, opt + 28)? as u64;
            let sub = read_u16(bytes, opt + 68)?;
            (PeArch::X86, ep, base, sub)
        }
        0x020B => {
            // PE32+ (64-bit Windows .exe)
            let ep = read_u32(bytes, opt + 16)?;
            let base = read_u64(bytes, opt + 24)?;
            let sub = read_u16(bytes, opt + 68)?;
            (PeArch::X64, ep, base, sub)
        }
        _ => return Err("Unsupported PE Optional Header magic"),
    };

    Ok(PeInfo {
        arch,
        machine,
        sections,
        entry_point,
        image_base,
        subsystem,
    })
}
