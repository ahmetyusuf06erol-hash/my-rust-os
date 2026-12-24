const CANARY_MAGIC: u64 = 0xDEADBEEFDEADBEEF;

#[repr(C)]
struct StackGuardPage {
    canary: u64,
    padding: [u8; 4080],
}

impl StackGuardPage {
    /// Checks if the canary in the stack guard page is intact.
    pub fn is_canary_intact(&self) -> bool {
        self.canary == CANARY_MAGIC
    }

    /// Checks if the given stack pointer is within a guard page.
    pub fn is_in_guard_page(stack_ptr: *const u8) -> bool {
        let guard_page = stack_ptr as usize & !4095;
        guard_page == (stack_ptr as usize & !4095) + 4096
    }
}
