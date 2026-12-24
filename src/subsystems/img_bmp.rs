use core::mem::size_of;

const BMP_SIGNATURE: [u8; 2] = [b'B', b'M'];

#[derive(Debug)]
pub struct BmpHeader {
    pub pixel_offset: u32,
    pub width: u32,
    pub height: u32,
    pub bits_per_pixel: u16,
}

impl BmpHeader {
    pub fn parse(data: &[u8]) -> Result<Self, &'static str> {
        if data.len() < size_of::<BmpHeader>() {
            return Err("Data too short for BMP header");
        }

        if &data[0..2] != &BMP_SIGNATURE {
            return Err("Invalid BMP signature");
        }

        let pixel_offset = u32::from_le_bytes([data[10], data[11], data[12], data[13]]);
        let width = u32::from_le_bytes([data[18], data[19], data[20], data[21]]);
        let height = u32::from_le_bytes([data[22], data[23], data[24], data[25]]);
        let bits_per_pixel = u16::from_le_bytes([data[28], data[29]]);

        Ok(BmpHeader {
            pixel_offset,
            width,
            height,
            bits_per_pixel,
        })
    }
}
