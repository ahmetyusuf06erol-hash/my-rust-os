#[repr(C)]
pub struct ModelMetadata {
    /// Version of the Intermediate Representation
    ir_version: u32,
    /// Version of the operator set
    opset_version: u32,
    /// Estimated number of parameters in millions
    param_millions: u32,
    /// Indicates if the operator set is supported
    is_supported_opset: bool,
}

impl ModelMetadata {
    /// Creates a new `ModelMetadata` instance
    pub const fn new(ir_version: u32, opset_version: u32, param_millions: u32, is_supported_opset: bool) -> Self {
        Self {
            ir_version,
            opset_version,
            param_millions,
            is_supported_opset,
        }
    }

    /// Checks if the model metadata is supported
    pub const fn is_supported(&self) -> bool {
        self.is_supported_opset
    }

    /// Returns the IR version
    pub const fn ir_version(&self) -> u32 {
        self.ir_version
    }

    /// Returns the operator set version
    pub const fn opset_version(&self) -> u32 {
        self.opset_version
    }
}
