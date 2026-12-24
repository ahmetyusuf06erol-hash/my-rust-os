// Co-authored with local qwen2.5-coder:7b (reviewed & fixed mut static ptr, CAS loop & overflow checks)

use core::ptr::addr_of_mut;
use core::sync::atomic::{AtomicUsize, Ordering};

pub const HEAP_SIZE: usize = 64 * 1024;
static mut HEAP: [u8; HEAP_SIZE] = [0; HEAP_SIZE];
static NEXT_FREE: AtomicUsize = AtomicUsize::new(0);

pub struct BumpAllocator;

impl BumpAllocator {
    pub const fn new() -> Self {
        Self
    }

    pub fn alloc(&self, size: usize, align: usize) -> Option<*mut u8> {
        if align == 0 || !align.is_power_of_two() {
            return None;
        }
        let mut current = NEXT_FREE.load(Ordering::Relaxed);
        loop {
            let aligned = current.checked_add(align - 1)? & !(align - 1);
            let next = aligned.checked_add(size)?;
            if next > HEAP_SIZE {
                return None;
            }
            match NEXT_FREE.compare_exchange_weak(
                current,
                next,
                Ordering::SeqCst,
                Ordering::Relaxed,
            ) {
                Ok(_) => {
                    let base = addr_of_mut!(HEAP) as *mut u8;
                    return Some(unsafe { base.add(aligned) });
                }
                Err(actual) => current = actual,
            }
        }
    }
}
