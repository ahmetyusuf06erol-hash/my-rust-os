pub const IMAGE_FILE_MACHINE_AMD64: u16 = 0x8664;
pub const IMAGE_FILE_MACHINE_I386: u16 = 0x014C;

pub const fn is_64bit_machine(m: u16) -> bool {
    m == IMAGE_FILE_MACHINE_AMD64
}
