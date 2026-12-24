const DXBC_MAGIC: &[u8; 4] = b"DXBC";
const SPIR_V_MAGIC: u32 = 0x07230203;

/// Checks if the provided data has the DXBC magic header.
fn is_dxbc_magic(data: &[u8]) -> bool {
    data.len() >= 4 && data[0..4] == *DXBC_MAGIC
}

/// Checks if the provided data has the SPIR-V magic header.
fn is_spirv_magic(data: &[u8]) -> bool {
    data.len() >= 4 && u32::from_le_bytes([data[0], data[1], data[2], data[3]]) == SPIR_V_MAGIC
}

/// Returns the name of the shader stage based on the stage ID.
fn shader_stage_name(stage: u32) -> &'static str {
    match stage {
        0 => "Vertex",
        1 => "Hull",
        2 => "Domain",
        3 => "Geometry",
        4 => "Pixel",
        5 => "Compute",
        _ => "Unknown",
    }
}
