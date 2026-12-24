#[repr(C)]
pub struct CudaComputeContext {
    /// Major version of the SM architecture
    sm_major: u8,
    /// Minor version of the SM architecture
    sm_minor: u8,
    /// VRAM size in megabytes
    vram_mb: u32,
    /// Warp size of the GPU
    warp_size: u32,
    /// Maximum number of threads per block
    max_threads_per_block: u32,
}

impl CudaComputeContext {
    /// Creates a new `CudaComputeContext` with default values for warp size and max threads per block.
    pub const fn new(sm_major: u8, sm_minor: u8, vram_mb: u32) -> Self {
        Self {
            sm_major,
            sm_minor,
            vram_mb,
            warp_size: 32,
            max_threads_per_block: 1024,
        }
    }

    /// Returns the total number of threads per multiprocessor.
    pub const fn threads_per_multiprocessor(&self) -> u32 {
        self.warp_size * self.max_threads_per_block
    }

    /// Returns the total number of blocks per multiprocessor.
    pub fn blocks_per_multiprocessor(&self, max_blocks: u32) -> u32 {
        max_blocks
    }

    /// Returns the total number of threads per multiprocessor considering the maximum number of blocks.
    pub fn total_threads_per_multiprocessor(&self, max_blocks: u32) -> u32 {
        self.threads_per_multiprocessor() * self.blocks_per_multiprocessor(max_blocks)
    }
}
