use core::slice;

#[repr(C)]
struct Elf64Header {
    e_ident: [u8; 16],
    e_type: u16,
    e_machine: u16,
    e_entry: u64,
    // ... other fields
}

/// Validates the ELF64 header of a binary.
///
/// # Arguments
///
/// * `header` - A slice containing the binary data.
///
/// # Returns
///
/// * `bool` - `true` if the header is valid, `false` otherwise.
fn validate_elf_header(header: &[u8]) -> bool {
    if header.len() < 64 {
        return false;
    }

    let elf_header = unsafe { &*(header.as_ptr() as *const Elf64Header) };

    if elf_header.e_ident[0] != 0x7F || elf_header.e_ident[1] != b'E' || elf_header.e_ident[2] != b'L' || elf_header.e_ident[3] != b'F' {
        return false;
    }

    if elf_header.e_ident[4] != 2 {
        return false;
    }

    elf_header.e_type == 2 && elf_header.e_machine == 0x3E
}

/// Extracts the entry point from the ELF64 header.
///
/// # Arguments
///
/// * `header` - A slice containing the binary data.
///
/// # Returns
///
/// * `Option<u64>` - The entry point if the header is valid, `None` otherwise.
fn extract_entry_point(header: &[u8]) -> Option<u64> {
    if validate_elf_header(header) {
        let elf_header = unsafe { &*(header.as_ptr() as *const Elf64Header) };
        Some(elf_header.e_entry)
    } else {
        None
    }
}

/// Checks if the binary is an ELF64 executable.
///
/// # Arguments
///
/// * `header` - A slice containing the binary data.
///
/// # Returns
///
/// * `bool` - `true` if the binary is an ELF64 executable, `false` otherwise.
fn is_elf64_executable(header: &[u8]) -> bool {
    validate_elf_header(header) && extract_entry_point(header).is_some()
}
