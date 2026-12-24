#[derive(Copy, Clone)]
pub struct Pe32Info {
    pub entry_rva: u32,
    pub image_base: u32,
    pub size_of_image: u32,
    pub subsystem: u16,
    pub num_sections: u16,
}

pub fn parse_pe32(data: &[u8]) -> Option<Pe32Info> {
    if data.len() < 0x40 {
        return None;
    }

    if &data[0..2] != b"MZ" {
        return None;
    }

    let pe_off = u32::from_le_bytes(data[0x3C..0x40].try_into().ok()?) as usize;
    let opt_off = pe_off.checked_add(24)?;
    if opt_off.checked_add(72)? > data.len() {
        return None;
    }

    if &data[pe_off..pe_off + 4] != b"PE\0\0" {
        return None;
    }

    if u16::from_le_bytes(data[opt_off..opt_off + 2].try_into().ok()?) != 0x010B {
        return None;
    }

    let entry_rva = u32::from_le_bytes(data[opt_off + 16..opt_off + 20].try_into().ok()?);
    let image_base = u32::from_le_bytes(data[opt_off + 28..opt_off + 32].try_into().ok()?);
    let size_of_image = u32::from_le_bytes(data[opt_off + 56..opt_off + 60].try_into().ok()?);
    let subsystem = u16::from_le_bytes(data[opt_off + 68..opt_off + 70].try_into().ok()?);
    let num_sections = u16::from_le_bytes(data[pe_off + 6..pe_off + 8].try_into().ok()?);

    Some(Pe32Info {
        entry_rva,
        image_base,
        size_of_image,
        subsystem,
        num_sections,
    })
}
