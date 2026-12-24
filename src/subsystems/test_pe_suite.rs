const PE32_MAGIC: u16 = 0x010B;
const PE32_PLUS_MAGIC: u16 = 0x020B;

/// Checks if the provided magic number is a valid PE (Portable Executable) magic number.
fn check_pe_magic(magic: u16) -> bool {
    magic == PE32_MAGIC || magic == PE32_PLUS_MAGIC
}

/// Parses the PE header from the given buffer.
fn parse_pe_header(buffer: &[u8]) -> Option<&[u8]> {
    if buffer.len() < 4 {
        return None;
    }
    let magic = u16::from_le_bytes([buffer[0], buffer[1]]);
    if !check_pe_magic(magic) {
        return None;
    }
    Some(&buffer[2..])
}

/// Extracts the PE file header from the given buffer.
fn extract_pe_header(buffer: &[u8]) -> Option<&[u8]> {
    parse_pe_header(buffer)
}

fn main() {
    let pe_magic = 0x020B; // Example magic number
    assert!(check_pe_magic(pe_magic), "Invalid PE magic number");
}
