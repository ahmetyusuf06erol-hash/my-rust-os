#[repr(C)]
pub struct ComputeEngineDescriptor {
    /// Number of Execution Units in the compute engine.
    pub eu_count: u32,
    /// Number of subslices in the compute engine.
    pub subslice_count: u32,
    /// SIMD width of the compute engine.
    pub simd_width: u32,
}

impl ComputeEngineDescriptor {
    /// Creates a new `ComputeEngineDescriptor` with the given parameters.
    pub const fn new(eu_count: u32, subslice_count: u32, simd_width: u32) -> Self {
        Self {
            eu_count,
            subslice_count,
            simd_width,
        }
    }

    /// Returns the total number of threads in the compute engine.
    pub const fn total_threads(&self) -> u32 {
        self.eu_count * self.subslice_count * self.simd_width
    }

    /// Checks if the descriptor is valid.
    pub fn is_valid(&self) -> bool {
        self.eu_count > 0 && self.subslice_count > 0 && self.simd_width > 0
    }

    /// Returns the number of execution units per subslice.
    pub fn eu_per_subslice(&self) -> u32 {
        self.eu_count / self.subslice_count
    }
}
