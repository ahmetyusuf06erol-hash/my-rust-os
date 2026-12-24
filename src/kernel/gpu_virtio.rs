pub const fn is_bochs_vga(vendor: u16, device: u16) -> bool {
    (vendor == 0x1234 && device == 0x1111) || (vendor == 0x80EE && device == 0xBEEF)
}

pub const fn is_virtio_gpu(vendor: u16, device: u16) -> bool {
    vendor == 0x1AF4 && device == 0x1050
}

#[derive(Copy, Clone)]
pub struct DisplayMode {
    pub width: u32,
    pub height: u32,
    pub bpp: u8,
}

impl DisplayMode {
    pub const fn framebuffer_bytes(&self) -> usize {
        (self.width as usize * self.height as usize * self.bpp as usize) / 8
    }
}
