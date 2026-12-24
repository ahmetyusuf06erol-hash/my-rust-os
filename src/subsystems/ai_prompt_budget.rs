pub struct ContextWindowTokenBudget {
    max_tokens: u32,
    used_tokens: u32,
}

impl ContextWindowTokenBudget {
    /// Creates a new `ContextWindowTokenBudget` with the specified maximum tokens.
    pub fn new(max_tokens: u32) -> Self {
        ContextWindowTokenBudget {
            max_tokens,
            used_tokens: 0,
        }
    }

    /// Attempts to reserve a certain number of tokens. Returns `true` if successful, `false` otherwise.
    pub fn reserve(&mut self, tokens: u32) -> bool {
        if self.used_tokens + tokens <= self.max_tokens {
            self.used_tokens += tokens;
            true
        } else {
            false
        }
    }

    /// Returns the number of tokens that can still be used.
    pub fn remaining(&self) -> u32 {
        self.max_tokens - self.used_tokens
    }

    /// Returns the percentage of tokens that have been used.
    pub fn utilization_pct(&self) -> u32 {
        if self.max_tokens == 0 {
            0
        } else {
            (self.used_tokens * 100) / self.max_tokens
        }
    }
}
