/// A guard for disabling and enabling preemption.
pub struct PreemptionGuard {
    depth: u32,
}

impl PreemptionGuard {
    /// Disables preemption and returns a guard.
    pub fn disable() -> Self {
        unsafe {
            // Disable preemption
            core::arch::asm!("cli");
            PreemptionGuard { depth: 1 }
        }
    }

    /// Enables preemption.
    pub fn enable(self) {
        unsafe {
            // Enable preemption
            core::arch::asm!("sti");
        }
    }

    /// Checks if preemption is enabled.
    pub fn is_preemptible() -> bool {
        unsafe {
            // Check if preemption is enabled
            let flags: u32;
            core::arch::asm!("pushf; pop {}", out(reg) flags);
            (flags & (1 << 9)) == 0
        }
    }
}
