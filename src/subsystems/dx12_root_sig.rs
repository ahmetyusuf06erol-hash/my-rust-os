#[repr(C)]
pub struct RootSignatureParameterDescriptor {
    /// Type of parameter
    pub param_kind: ParamKind,
    /// Shader visibility
    pub shader_visibility: ShaderVisibility,
    /// Number of dwords
    pub count_dwords: u32,
}

#[repr(u32)]
pub enum ParamKind {
    /// Constant buffer view
    Cbv = 0,
    /// Shader resource view
    Srv = 1,
    /// Unordered access view
    Uav = 2,
    /// Constants
    Constants = 3,
}

#[repr(u32)]
pub enum ShaderVisibility {
    /// All shaders
    All = 0,
    /// Vertex shader
    Vertex = 1,
    /// Hull shader
    Hull = 2,
    /// Domain shader
    Domain = 3,
    /// Geometry shader
    Geometry = 4,
    /// Pixel shader
    Pixel = 5,
}

impl RootSignatureParameterDescriptor {
    /// Creates a new RootSignatureParameterDescriptor with the given parameters.
    pub fn new(param_kind: ParamKind, shader_visibility: ShaderVisibility, count_dwords: u32) -> Self {
        Self {
            param_kind,
            shader_visibility,
            count_dwords,
        }
    }

    /// Returns the size of the descriptor in bytes.
    pub fn size_in_bytes(&self) -> usize {
        core::mem::size_of::<Self>()
    }
}
