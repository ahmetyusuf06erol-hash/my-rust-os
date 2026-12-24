/// Tracks key-value cache usage for a language model.
pub struct KVCacheTracker {
    /// Maximum context size.
    max_ctx: usize,
    /// Current number of tokens.
    cur_tokens: usize,
    /// Number of layers in the model.
    layers: usize,
    /// Dimension of the head in each layer.
    head_dim: usize,
    /// Total bytes used by the key-value cache.
    kv_bytes_used: usize,
}

impl KVCacheTracker {
    /// Creates a new `KVCacheTracker`.
    pub fn new(max_ctx: usize, layers: usize, head_dim: usize) -> Self {
        KVCacheTracker {
            max_ctx,
            cur_tokens: 0,
            layers,
            head_dim,
            kv_bytes_used: 0,
        }
    }

    /// Adds tokens to the cache.
    pub fn add_tokens(&mut self, tokens: usize) {
        if self.cur_tokens + tokens > self.max_ctx {
            panic!("Token overflow");
        }
        self.cur_tokens += tokens;
        self.kv_bytes_used += tokens * self.layers * self.head_dim * 4;
    }

    /// Removes tokens from the cache.
    pub fn remove_tokens(&mut self, tokens: usize) {
        if self.cur_tokens < tokens {
            panic!("Token underflow");
        }
        self.cur_tokens -= tokens;
        self.kv_bytes_used -= tokens * self.layers * self.head_dim * 4;
    }

    /// Gets the total bytes used by the key-value cache.
    pub fn get_kv_bytes_used(&self) -> usize {
        self.kv_bytes_used
    }

    /// Checks if adding tokens would cause an overflow.
    pub fn would_overflow(&self, tokens: usize) -> bool {
        self.cur_tokens + tokens > self.max_ctx
    }

    /// Checks if removing tokens would cause an underflow.
    pub fn would_underflow(&self, tokens: usize) -> bool {
        self.cur_tokens < tokens
    }
}
