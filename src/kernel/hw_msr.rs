pub const IA32_APIC_BASE: u32 = 0x1B;
pub const IA32_EFER: u32 = 0xC000_0080;
pub const IA32_STAR: u32 = 0xC000_0081;
pub const IA32_LSTAR: u32 = 0xC000_0082;
pub const IA32_FS_BASE: u32 = 0xC000_0100;
pub const IA32_GS_BASE: u32 = 0xC000_0101;

pub fn msr_name(msr: u32) -> &'static str {
    match msr {
        IA32_APIC_BASE => "IA32_APIC_BASE",
        IA32_EFER => "IA32_EFER",
        IA32_STAR => "IA32_STAR",
        IA32_LSTAR => "IA32_LSTAR",
        IA32_FS_BASE => "IA32_FS_BASE",
        IA32_GS_BASE => "IA32_GS_BASE",
        _ => "Unknown MSR",
    }
}
