pub extern "win64" fn gdi_create_solid_brush(colorref: u32) -> u64 {
    0x00BB_0000_0000_0000 | (colorref as u64 & 0x00FF_FFFF)
}

pub extern "win64" fn gdi_delete_object(_h: u64) -> u32 {
    1
}
