#[derive(Copy, Clone, PartialEq, Eq)]
pub enum DxgiFormat {
    B8G8R8A8Unorm,
    R8G8B8A8Unorm,
    R16G16B16A16Float,
}

#[derive(Copy, Clone)]
pub struct SwapChainDesc {
    pub width: u32,
    pub height: u32,
    pub buffers: u32,
    pub format: DxgiFormat,
}

impl SwapChainDesc {
    pub const fn bytes_per_pixel(f: DxgiFormat) -> usize {
        match f {
            DxgiFormat::B8G8R8A8Unorm => 4,
            DxgiFormat::R8G8B8A8Unorm => 4,
            DxgiFormat::R16G16B16A16Float => 8,
        }
    }
}
