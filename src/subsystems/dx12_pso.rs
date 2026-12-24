use core::hash::{Hash, Hasher};

/// Represents a unique key for a DirectX 12 pipeline state object.
#[derive(Hash, PartialEq, Eq)]
struct PipelineStateKey {
    vs_hash: u64,
    ps_hash: u64,
    rtv_format: u32,
    msaa_samples: u32,
    compute_pso_key: bool,
}

impl PipelineStateKey {
    /// Creates a new `PipelineStateKey`.
    fn new(vs_hash: u64, ps_hash: u64, rtv_format: u32, msaa_samples: u32, compute_pso_key: bool) -> Self {
        PipelineStateKey {
            vs_hash,
            ps_hash,
            rtv_format,
            msaa_samples,
            compute_pso_key,
        }
    }

    /// Computes a hash for the pipeline state key.
    fn compute_hash(&self) -> u64 {
        let mut hasher = core::hash::SipHasher::new();
        hasher.write_u64(self.vs_hash);
        hasher.write_u64(self.ps_hash);
        hasher.write_u32(self.rtv_format);
        hasher.write_u32(self.msaa_samples);
        hasher.write_u8(if self.compute_pso_key { 1 } else { 0 });
        hasher.finish()
    }

    /// Checks if the pipeline state key is for a compute shader.
    fn is_compute_shader(&self) -> bool {
        self.compute_pso_key
    }

    /// Checks if the pipeline state key is for a graphics shader.
    fn is_graphics_shader(&self) -> bool {
        !self.compute_pso_key
    }
}
