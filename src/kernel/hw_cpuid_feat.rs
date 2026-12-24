#[derive(Copy, Clone)]
pub struct CpuFeatures {
    pub sse: bool,
    pub sse2: bool,
    pub avx: bool,
    pub apic: bool,
    pub x2apic: bool,
}

pub const fn decode_cpuid1(ecx: u32, edx: u32) -> CpuFeatures {
    CpuFeatures {
        sse: (edx & (1 << 25)) != 0,
        sse2: (edx & (1 << 26)) != 0,
        avx: (ecx & (1 << 28)) != 0,
        apic: (edx & (1 << 9)) != 0,
        x2apic: (ecx & (1 << 21)) != 0,
    }
}
