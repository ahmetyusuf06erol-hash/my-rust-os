#[derive(Debug)]
pub struct Tpm2CommandHeader {
    pub tag: u16,
    pub size: u32,
    pub cmd_code: u32,
}

impl Tpm2CommandHeader {
    /// Parses a byte slice into a `Tpm2CommandHeader`.
    pub fn parse(data: &[u8]) -> Result<Self, &'static str> {
        if data.len() < 12 {
            return Err("Data too short");
        }
        let tag = u16::from_be_bytes([data[0], data[1]]);
        let size = u32::from_be_bytes([data[2], data[3], data[4], data[5]]);
        let cmd_code = u32::from_be_bytes([data[6], data[7], data[8], data[9]]);
        Ok(Tpm2CommandHeader { tag, size, cmd_code })
    }

    /// Checks if the header size matches the data length.
    pub fn validate_size(&self, data: &[u8]) -> Result<(), &'static str> {
        if data.len() != self.size as usize {
            Err("Data size mismatch")
        } else {
            Ok(())
        }
    }

    /// Checks if the header tag is valid.
    pub fn validate_tag(&self) -> Result<(), &'static str> {
        if self.tag != 0x8000 {
            Err("Invalid header tag")
        } else {
            Ok(())
        }
    }
}

#[derive(Debug)]
pub struct Tpm2ResponseHeader {
    pub tag: u16,
    pub size: u32,
    pub response_code: u32,
}

impl Tpm2ResponseHeader {
    /// Parses a byte slice into a `Tpm2ResponseHeader`.
    pub fn parse(data: &[u8]) -> Result<Self, &'static str> {
        if data.len() < 12 {
            return Err("Data too short");
        }
        let tag = u16::from_be_bytes([data[0], data[1]]);
        let size = u32::from_be_bytes([data[2], data[3], data[4], data[5]]);
        let response_code = u32::from_be_bytes([data[6], data[7], data[8], data[9]]);
        Ok(Tpm2ResponseHeader { tag, size, response_code })
    }

    /// Checks if the header size matches the data length.
    pub fn validate_size(&self, data: &[u8]) -> Result<(), &'static str> {
        if data.len() != self.size as usize {
            Err("Data size mismatch")
        } else {
            Ok(())
        }
    }

    /// Checks if the header tag is valid.
    pub fn validate_tag(&self) -> Result<(), &'static str> {
        if self.tag != 0x8001 {
            Err("Invalid header tag")
        } else {
            Ok(())
        }
    }
}
