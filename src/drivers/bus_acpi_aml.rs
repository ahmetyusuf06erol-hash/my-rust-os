pub fn is_mcfg(sig: &[u8; 4]) -> bool {
    sig == b"MCFG"
}

pub fn is_madt(sig: &[u8; 4]) -> bool {
    sig == b"APIC"
}

pub fn is_fadt(sig: &[u8; 4]) -> bool {
    sig == b"FACP"
}
