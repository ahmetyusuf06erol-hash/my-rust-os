use core::ptr::NonNull;

/// Represents a Transfer Request Block (TRB) in the XHCI ring.
pub struct TRB {
    data: [u32; 4],
}

impl TRB {
    /// Creates a new TRB with the given data.
    pub fn new(data: [u32; 4]) -> Self {
        TRB { data }
    }

    /// Checks if the cycle bit is set.
    pub fn cycle_bit(&self) -> bool {
        self.data[0] & 0x00000001 != 0
    }

    /// Sets the cycle bit to the given value.
    pub fn set_cycle_bit(&mut self, bit: bool) {
        if bit {
            self.data[0] |= 0x00000001;
        } else {
            self.data[0] &= !0x00000001;
        }
    }
}

/// Represents a pointer to a TRB in the XHCI ring.
pub struct TRBPointer {
    ptr: NonNull<TRB>,
    cycle_bit: bool,
}

impl TRBPointer {
    /// Creates a new TRBPointer with the given TRB pointer.
    pub fn new(ptr: NonNull<TRB>) -> Self {
        TRBPointer { ptr, cycle_bit: false }
    }

    /// Enqueues a new TRB at the current pointer and advances the pointer.
    pub fn enqueue(&mut self, trb: TRB) {
        unsafe {
            self.ptr.as_mut().data = trb.data;
        }
        self.cycle_bit = !self.cycle_bit;
        self.advance();
    }

    /// Advances the pointer to the next TRB.
    pub fn advance(&mut self) {
        self.ptr = unsafe { NonNull::new_unchecked(self.ptr.as_ptr().add(1)) };
    }
}
