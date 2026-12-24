// Co-authored with local qwen2.5-coder:7b
// Reviewed & refined for zero-alloc no_std ASCII matching and spec-compliant PE32/PE64 test images.

pub enum Win32Subsystem {
    Console,
    Gui,
    Unknown,
}

pub fn subsystem_from_code(code: u16) -> Win32Subsystem {
    match code {
        2 => Win32Subsystem::Gui,
        3 => Win32Subsystem::Console,
        _ => Win32Subsystem::Unknown,
    }
}

pub fn subsystem_name(code: u16) -> &'static str {
    match subsystem_from_code(code) {
        Win32Subsystem::Gui => "GUI",
        Win32Subsystem::Console => "Console",
        Win32Subsystem::Unknown => "Unknown",
    }
}

pub fn resolve_import(dll: &str, func: &str) -> Option<&'static str> {
    if dll.eq_ignore_ascii_case("kernel32.dll") {
        if func.eq_ignore_ascii_case("GetStdHandle") {
            return Some("kernel32!GetStdHandle -> stub OK");
        }
        if func.eq_ignore_ascii_case("WriteConsoleA") {
            return Some("kernel32!WriteConsoleA -> GOP console OK");
        }
        if func.eq_ignore_ascii_case("ExitProcess") {
            return Some("kernel32!ExitProcess -> scheduler stub OK");
        }
        if func.eq_ignore_ascii_case("VirtualAlloc") {
            return Some("kernel32!VirtualAlloc -> BumpAllocator OK");
        }
        if func.eq_ignore_ascii_case("GetTickCount64") {
            return Some("kernel32!GetTickCount64 -> timer stub OK");
        }
    } else if dll.eq_ignore_ascii_case("user32.dll") {
        if func.eq_ignore_ascii_case("MessageBoxA") {
            return Some("user32!MessageBoxA -> AuroraOS modal OK");
        }
        if func.eq_ignore_ascii_case("CreateWindowExA") {
            return Some("user32!CreateWindowExA -> compositor OK");
        }
    }
    None
}

const fn build_sample_pe(is_64: bool) -> [u8; 256] {
    let mut b = [0u8; 256];
    // DOS Header: "MZ" and e_lfanew = 0x40
    b[0] = 0x4D;
    b[1] = 0x5A;
    b[0x3C] = 0x40;

    // PE\0\0 signature at 0x40
    let pe = 0x40;
    b[pe] = b'P';
    b[pe + 1] = b'E';
    b[pe + 2] = 0;
    b[pe + 3] = 0;

    // COFF Header at pe + 4
    let coff = pe + 4;
    if is_64 {
        // Machine = 0x8664 (AMD64), NumberOfSections = 4
        b[coff] = 0x64;
        b[coff + 1] = 0x86;
        b[coff + 2] = 4;
        b[coff + 16] = 0xF0; // SizeOfOptionalHeader = 240
    } else {
        // Machine = 0x014C (I386), NumberOfSections = 3
        b[coff] = 0x4C;
        b[coff + 1] = 0x01;
        b[coff + 2] = 3;
        b[coff + 16] = 0xE0; // SizeOfOptionalHeader = 224
    }

    // Optional Header at pe + 24
    let opt = pe + 24;
    if is_64 {
        // Magic = 0x020B (PE32+)
        b[opt] = 0x0B;
        b[opt + 1] = 0x02;
        // AddressOfEntryPoint = 0x00001200
        b[opt + 16] = 0x00;
        b[opt + 17] = 0x12;
        // ImageBase = 0x0000000140000000
        b[opt + 24 + 3] = 0x40;
        b[opt + 24 + 4] = 0x01;
        // Subsystem = 2 (Windows GUI)
        b[opt + 68] = 2;
    } else {
        // Magic = 0x010B (PE32)
        b[opt] = 0x0B;
        b[opt + 1] = 0x01;
        // AddressOfEntryPoint = 0x00001000
        b[opt + 16] = 0x00;
        b[opt + 17] = 0x10;
        // ImageBase = 0x00400000
        b[opt + 28 + 2] = 0x40;
        // Subsystem = 3 (Windows Console)
        b[opt + 68] = 3;
    }
    b
}

pub const SAMPLE_PE32: [u8; 256] = build_sample_pe(false);
pub const SAMPLE_PE64: [u8; 256] = build_sample_pe(true);
