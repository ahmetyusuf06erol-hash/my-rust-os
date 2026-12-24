// Co-authored with local qwen2.5-coder:7b
// Reviewed & completed: safe bounds-checked IMAGE_SECTION_HEADER parser + BumpAllocator section mapper.

use crate::kernel::memory::BumpAllocator;

#[derive(Copy, Clone)]
pub struct PeSection {
    pub name: [u8; 8],
    pub virtual_size: u32,
    pub virtual_address: u32,
    pub raw_size: u32,
    pub raw_ptr: u32,
}

impl PeSection {
    pub const fn empty() -> Self {
        Self {
            name: [0; 8],
            virtual_size: 0,
            virtual_address: 0,
            raw_size: 0,
            raw_ptr: 0,
        }
    }

    pub fn name_str(&self) -> &str {
        let len = self.name.iter().position(|&b| b == 0).unwrap_or(8);
        core::str::from_utf8(&self.name[..len]).unwrap_or("????")
    }
}

pub struct PeLoadedImage {
    pub section_count: usize,
    pub sections: [PeSection; 8],
    pub entry_rva: u32,
    pub image_base: u64,
    pub is_64bit: bool,
    pub mapped_ptr: usize,
    pub mapped_bytes: usize,
}

fn r_u16(b: &[u8], o: usize) -> Result<u16, &'static str> {
    let s = b.get(o..o.checked_add(2).ok_or("overflow")?).ok_or("EOF u16")?;
    Ok(u16::from_le_bytes([s[0], s[1]]))
}

fn r_u32(b: &[u8], o: usize) -> Result<u32, &'static str> {
    let s = b.get(o..o.checked_add(4).ok_or("overflow")?).ok_or("EOF u32")?;
    Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn r_u64(b: &[u8], o: usize) -> Result<u64, &'static str> {
    let s = b.get(o..o.checked_add(8).ok_or("overflow")?).ok_or("EOF u64")?;
    Ok(u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
}

pub fn parse_and_map(bytes: &[u8], alloc: &BumpAllocator) -> Result<PeLoadedImage, &'static str> {
    if bytes.len() < 64 || &bytes[0..2] != b"MZ" {
        return Err("Invalid DOS/MZ header");
    }
    let pe = r_u32(bytes, 0x3C)? as usize;
    let sig = bytes.get(pe..pe.checked_add(4).ok_or("overflow")?).ok_or("Invalid e_lfanew")?;
    if sig != b"PE\0\0" {
        return Err("Invalid PE signature");
    }

    let num_sec = r_u16(bytes, pe + 6)? as usize;
    let opt_size = r_u16(bytes, pe + 20)? as usize;
    let magic = r_u16(bytes, pe + 24)?;
    let is_64bit = match magic {
        0x010B => false,
        0x020B => true,
        _ => return Err("Unsupported PE magic"),
    };

    let entry_rva = r_u32(bytes, pe + 40)?;
    let image_base = if is_64bit {
        r_u64(bytes, pe + 48)?
    } else {
        r_u32(bytes, pe + 52)? as u64
    };

    let sec_table = pe.checked_add(24).and_then(|v| v.checked_add(opt_size)).ok_or("overflow")?;
    let count = num_sec.min(8);
    let mut sections = [PeSection::empty(); 8];
    let mut total_raw = 0usize;

    for i in 0..count {
        let off = sec_table + i * 40;
        let hdr = bytes.get(off..off + 40).ok_or("Truncated section header")?;
        let mut name = [0u8; 8];
        name.copy_from_slice(&hdr[0..8]);
        let virtual_size = r_u32(bytes, off + 8)?;
        let virtual_address = r_u32(bytes, off + 12)?;
        let raw_size = r_u32(bytes, off + 16)?;
        let raw_ptr = r_u32(bytes, off + 20)?;
        total_raw = total_raw.saturating_add(raw_size as usize);
        sections[i] = PeSection {
            name,
            virtual_size,
            virtual_address,
            raw_size,
            raw_ptr,
        };
    }

    // Allocate kernel memory via BumpAllocator and copy raw section payloads
    let alloc_size = total_raw.clamp(64, 16384);
    let ptr = alloc.alloc(alloc_size, 16).ok_or("Kernel heap full")?;
    let mut cursor = 0usize;
    for i in 0..count {
        let s = sections[i];
        let rp = s.raw_ptr as usize;
        let rs = s.raw_size as usize;
        if let Some(src) = bytes.get(rp..rp.saturating_add(rs)) {
            let copy_len = src.len().min(alloc_size.saturating_sub(cursor));
            unsafe {
                core::ptr::copy_nonoverlapping(src.as_ptr(), ptr.add(cursor), copy_len);
            }
            cursor += copy_len;
        }
    }

    Ok(PeLoadedImage {
        section_count: count,
        sections,
        entry_rva,
        image_base,
        is_64bit,
        mapped_ptr: ptr as usize,
        mapped_bytes: cursor,
    })
}
