#[derive(Copy, Clone)]
pub struct ExportDirInfo {
    pub num_functions: u32,
    pub num_names: u32,
    pub addr_of_funcs: u32,
    pub addr_of_names: u32,
    pub addr_of_ordinals: u32,
}

pub fn parse_export_dir(image: &[u8], export_rva: usize) -> Result<ExportDirInfo, &'static str> {
    if image.len() < export_rva + 40 {
        return Err("Image too small to contain export directory");
    }

    let num_functions = u32::from_le_bytes(image[export_rva + 20..export_rva + 24].try_into().unwrap());
    let num_names = u32::from_le_bytes(image[export_rva + 24..export_rva + 28].try_into().unwrap());
    let addr_of_funcs = u32::from_le_bytes(image[export_rva + 28..export_rva + 32].try_into().unwrap());
    let addr_of_names = u32::from_le_bytes(image[export_rva + 32..export_rva + 36].try_into().unwrap());
    let addr_of_ordinals = u32::from_le_bytes(image[export_rva + 36..export_rva + 40].try_into().unwrap());

    Ok(ExportDirInfo {
        num_functions,
        num_names,
        addr_of_funcs,
        addr_of_names,
        addr_of_ordinals,
    })
}
