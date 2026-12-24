// Real PE Base Relocation Engine (DataDirectory[5]: IMAGE_REL_BASED_DIR64 & IMAGE_REL_BASED_HIGHLOW)

const IMAGE_REL_BASED_HIGHLOW: u16 = 3;
const IMAGE_REL_BASED_DIR64: u16 = 10;

fn r_u16(b: &[u8], o: usize) -> Option<u16> {
    let s = b.get(o..o.checked_add(2)?)?;
    Some(u16::from_le_bytes([s[0], s[1]]))
}

fn r_u32(b: &[u8], o: usize) -> Option<u32> {
    let s = b.get(o..o.checked_add(4)?)?;
    Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// Applies PE base relocations in-place to `image` when loaded at `actual_base` instead of `preferred_base`.
/// Returns the number of patched relocation entries.
pub fn apply_relocations(
    image: &mut [u8],
    reloc_rva: usize,
    reloc_size: usize,
    preferred_base: u64,
    actual_base: u64,
) -> usize {
    if reloc_rva == 0 || reloc_size < 8 || preferred_base == actual_base {
        return 0;
    }
    let delta = actual_base.wrapping_sub(preferred_base);
    let end = reloc_rva.saturating_add(reloc_size).min(image.len());
    let mut off = reloc_rva;
    let mut count = 0usize;

    while off + 8 <= end {
        let page_rva = match r_u32(image, off) {
            Some(v) => v as usize,
            None => break,
        };
        let block_size = match r_u32(image, off + 4) {
            Some(v) if v >= 8 => v as usize,
            _ => break,
        };
        let entries = (block_size - 8) / 2;
        for i in 0..entries {
            let entry_off = off + 8 + i * 2;
            let entry = match r_u16(image, entry_off) {
                Some(v) => v,
                None => break,
            };
            let rel_type = entry >> 12;
            let page_off = (entry & 0x0FFF) as usize;
            let target = page_rva.saturating_add(page_off);

            if rel_type == IMAGE_REL_BASED_DIR64 && target + 8 <= image.len() {
                let mut cur = [0u8; 8];
                cur.copy_from_slice(&image[target..target + 8]);
                let patched = u64::from_le_bytes(cur).wrapping_add(delta);
                image[target..target + 8].copy_from_slice(&patched.to_le_bytes());
                count += 1;
            } else if rel_type == IMAGE_REL_BASED_HIGHLOW && target + 4 <= image.len() {
                let mut cur = [0u8; 4];
                cur.copy_from_slice(&image[target..target + 4]);
                let patched = u32::from_le_bytes(cur).wrapping_add(delta as u32);
                image[target..target + 4].copy_from_slice(&patched.to_le_bytes());
                count += 1;
            }
        }
        off = off.saturating_add(block_size);
    }
    count
}
