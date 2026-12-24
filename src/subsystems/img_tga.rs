use core::mem::size_of;

const TGA_HEADER_SIZE: usize = 18;

#[derive(Debug, PartialEq)]
pub enum TGAImageType {
    UncompressedTrueColor,
    UncompressedBlackAndWhite,
    UncompressedIndexedColor,
    RunLengthEncodedTrueColor,
    RunLengthEncodedBlackAndWhite,
    RunLengthEncodedIndexedColor,
    Unknown,
}

#[derive(Debug, PartialEq)]
pub struct TGAHeader {
    pub image_type: TGAImageType,
    pub width: u16,
    pub height: u16,
    pub bpp: u8,
    pub is_uncompressed_rgb: bool,
}

impl TGAHeader {
    /// Parses the TGA header from the given data.
    pub fn parse(data: &[u8]) -> Result<Self, &'static str> {
        if data.len() < TGA_HEADER_SIZE {
            return Err("Invalid TGA header size");
        }

        let image_type = match data[1] {
            2 => TGAImageType::UncompressedTrueColor,
            3 => TGAImageType::UncompressedBlackAndWhite,
            10 => TGAImageType::RunLengthEncodedTrueColor,
            11 => TGAImageType::RunLengthEncodedBlackAndWhite,
            _ => TGAImageType::Unknown,
        };

        let width = u16::from_le_bytes([data[12], data[13]]);
        let height = u16::from_le_bytes([data[14], data[15]]);
        let bpp = data[16];

        let is_uncompressed_rgb = matches!(image_type, TGAImageType::UncompressedTrueColor);

        Ok(TGAHeader {
            image_type,
            width,
            height,
            bpp,
            is_uncompressed_rgb,
        })
    }

    /// Checks if the TGA image is uncompressed and in RGB format.
    pub fn is_uncompressed_rgb(&self) -> bool {
        self.is_uncompressed_rgb
    }

    /// Returns the image width in pixels.
    pub fn width(&self) -> u16 {
        self.width
    }

    /// Returns the image height in pixels.
    pub fn height(&self) -> u16 {
        self.height
    }
}
