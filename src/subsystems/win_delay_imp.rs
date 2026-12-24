#[repr(C)]
pub struct DelayLoadImportDescriptor {
    pub attributes: u32,
    pub dll_rva: u32,
    pub iat_rva: u32,
    pub int_rva: u32,
    pub is_rva_based: u32,
}

impl DelayLoadImportDescriptor {
    /// Returns the RVA of the DLL name.
    pub fn dll_rva(&self) -> u32 {
        self.dll_rva
    }

    /// Returns the RVA of the Import Address Table.
    pub fn iat_rva(&self) -> u32 {
        self.iat_rva
    }
}
