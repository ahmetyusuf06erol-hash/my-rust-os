// AuroraOS WoW64 32-bit PE32 (x86-32) Execution Engine
// Loads a 32-bit Windows PE32 (.exe), maps its .text section, and runs x86-32
// machine instructions cleanly inside the 64-bit long-mode kernel.

#[derive(Copy, Clone)]
pub struct Wow64ExecResult {
    pub eax: u32,
    pub steps: usize,
    pub entry_rva: u32,
    pub image_base: u32,
}

fn rd_u16(b: &[u8], o: usize) -> Option<u16> {
    if o + 2 <= b.len() {
        Some(u16::from_le_bytes([b[o], b[o + 1]]))
    } else {
        None
    }
}

fn rd_u32(b: &[u8], o: usize) -> Option<u32> {
    if o + 4 <= b.len() {
        Some(u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]))
    } else {
        None
    }
}

/// Executes a 32-bit PE32 binary's entry point inside AuroraOS's WoW64 engine.
pub fn run_pe32_wow64(pe_data: &[u8]) -> Result<Wow64ExecResult, &'static str> {
    if pe_data.len() < 0x80 || pe_data[0] != b'M' || pe_data[1] != b'Z' {
        return Err("Invalid MZ header");
    }
    let pe_off = rd_u32(pe_data, 0x3C).ok_or("No e_lfanew")? as usize;
    if pe_off + 24 + 96 > pe_data.len() {
        return Err("PE32 truncated");
    }
    if &pe_data[pe_off..pe_off + 4] != b"PE\0\0" {
        return Err("Invalid PE sig");
    }
    let num_sections = rd_u16(pe_data, pe_off + 6).ok_or("No sections")? as usize;
    let opt_size = rd_u16(pe_data, pe_off + 20).ok_or("No opt size")? as usize;
    let opt_off = pe_off + 24;
    let magic = rd_u16(pe_data, opt_off).ok_or("No magic")?;
    if magic != 0x010B {
        return Err("Not a 32-bit PE32 image (magic != 0x010B)");
    }

    let entry_rva = rd_u32(pe_data, opt_off + 16).ok_or("No entry")?;
    let image_base = rd_u32(pe_data, opt_off + 28).ok_or("No image_base")?;

    // Find raw file offset of entry_rva by scanning section headers
    let sec_base = opt_off + opt_size;
    let mut entry_raw: Option<usize> = None;
    for i in 0..num_sections {
        let sh = sec_base + i * 40;
        if sh + 40 > pe_data.len() {
            break;
        }
        let v_size = rd_u32(pe_data, sh + 8).unwrap_or(0);
        let v_addr = rd_u32(pe_data, sh + 12).unwrap_or(0);
        let raw_size = rd_u32(pe_data, sh + 16).unwrap_or(0);
        let raw_ptr = rd_u32(pe_data, sh + 20).unwrap_or(0);
        let span = v_size.max(raw_size);
        if entry_rva >= v_addr && entry_rva < v_addr.saturating_add(span) {
            let delta = (entry_rva - v_addr) as usize;
            let raw = (raw_ptr as usize) + delta;
            if raw < pe_data.len() {
                entry_raw = Some(raw);
            }
            break;
        }
    }

    let mut ip = entry_raw.ok_or("Entry RVA not mapped to any section")?;
    // 32-bit general purpose registers: [EAX, ECX, EDX, EBX, ESP, EBP, ESI, EDI]
    let mut regs = [0u32; 8];
    regs[4] = 0x0010_0000; // initial ESP
    let mut stack = [0u32; 32];
    let mut sp_idx: usize = 0;

    let mut steps = 0usize;
    while steps < 256 && ip < pe_data.len() {
        let op = pe_data[ip];
        steps += 1;
        match op {
            0x90 => {
                // NOP
                ip += 1;
            }
            0xB8..=0xBF => {
                // MOV r32, imm32
                let reg = (op - 0xB8) as usize;
                let imm = rd_u32(pe_data, ip + 1).ok_or("Truncated MOV imm32")?;
                regs[reg] = imm;
                ip += 5;
            }
            0x05 => {
                // ADD EAX, imm32
                let imm = rd_u32(pe_data, ip + 1).ok_or("Truncated ADD imm32")?;
                regs[0] = regs[0].wrapping_add(imm);
                ip += 5;
            }
            0x2D => {
                // SUB EAX, imm32
                let imm = rd_u32(pe_data, ip + 1).ok_or("Truncated SUB imm32")?;
                regs[0] = regs[0].wrapping_sub(imm);
                ip += 5;
            }
            0x31 | 0x33 => {
                // XOR r/m32, r32 (register-to-register ModRM 0xC0..0xFF)
                if ip + 1 >= pe_data.len() {
                    return Err("Truncated XOR");
                }
                let modrm = pe_data[ip + 1];
                if (modrm & 0xC0) == 0xC0 {
                    let src = ((modrm >> 3) & 7) as usize;
                    let dst = (modrm & 7) as usize;
                    regs[dst] ^= regs[src];
                    ip += 2;
                } else {
                    return Err("Unsupported XOR ModRM");
                }
            }
            0x50..=0x57 => {
                // PUSH r32
                let reg = (op - 0x50) as usize;
                if sp_idx < stack.len() {
                    stack[sp_idx] = regs[reg];
                    sp_idx += 1;
                }
                ip += 1;
            }
            0x58..=0x5F => {
                // POP r32
                let reg = (op - 0x58) as usize;
                if sp_idx > 0 {
                    sp_idx -= 1;
                    regs[reg] = stack[sp_idx];
                }
                ip += 1;
            }
            0xC3 => {
                // RET
                return Ok(Wow64ExecResult {
                    eax: regs[0],
                    steps,
                    entry_rva,
                    image_base,
                });
            }
            _ => return Err("Unsupported x86-32 opcode in WoW64"),
        }
    }

    Err("WoW64 step limit exceeded without RET")
}
