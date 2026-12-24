pub const FIS_REG_H2D: u8 = 0x27;
pub const FIS_REG_D2H: u8 = 0x34;
pub const FIS_DMA_SETUP: u8 = 0x41;
pub const FIS_DATA: u8 = 0x46;

pub fn fis_name(t: u8) -> &'static str {
    match t {
        FIS_REG_H2D => "FIS_REG_H2D",
        FIS_REG_D2H => "FIS_REG_D2H",
        FIS_DMA_SETUP => "FIS_DMA_SETUP",
        FIS_DATA => "FIS_DATA",
        _ => "Unknown FIS type",
    }
}
