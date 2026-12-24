use core::num::NonZeroU32;

/// Represents the dispatch configuration for a compute shader.
pub struct ComputeShaderDispatch {
    total_threads: NonZeroU32,
    dispatch_groups_ceil: NonZeroU32,
}

impl ComputeShaderDispatch {
    /// Creates a new `ComputeShaderDispatch` instance.
    ///
    /// # Arguments
    ///
    /// * `total_threads` - The total number of threads to dispatch.
    /// * `group_size` - The size of each dispatch group.
    ///
    /// # Returns
    ///
    /// A new `ComputeShaderDispatch` instance.
    pub fn new(total_threads: NonZeroU32, group_size: NonZeroU32) -> Self {
        let dispatch_groups_ceil = (total_threads.get() + group_size.get() - 1) / group_size.get();
        Self {
            total_threads,
            dispatch_groups_ceil: NonZeroU32::new(dispatch_groups_ceil).unwrap(),
        }
    }

    /// Returns the total number of threads to dispatch.
    pub fn total_threads(&self) -> NonZeroU32 {
        self.total_threads
    }

    /// Returns the number of dispatch groups, rounded up.
    pub fn dispatch_groups_ceil(&self) -> NonZeroU32 {
        self.dispatch_groups_ceil
    }
}
