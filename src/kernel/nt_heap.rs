#[derive(Copy, Clone)]
pub struct HeapBlock {
    pub ptr: u64,
    pub size: usize,
    pub used: bool,
}

pub struct ProcessHeap {
    pub blocks: [HeapBlock; 32],
    pub next_addr: u64,
}

impl ProcessHeap {
    pub const fn new(base: u64) -> Self {
        ProcessHeap {
            blocks: [HeapBlock { ptr: 0, size: 0, used: false }; 32],
            next_addr: base,
        }
    }

    pub fn heap_alloc(&mut self, size: usize) -> Option<u64> {
        let aligned_size = (size + 15) & !15; // Align to 16 bytes
        for block in self.blocks.iter_mut() {
            if !block.used && block.size >= aligned_size {
                block.used = true;
                return Some(block.ptr);
            }
        }
        None
    }

    pub fn heap_free(&mut self, ptr: u64) -> bool {
        for block in self.blocks.iter_mut() {
            if block.ptr == ptr {
                block.used = false;
                return true;
            }
        }
        false
    }

    pub fn used_bytes(&self) -> usize {
        self.blocks
            .iter()
            .filter(|&block| block.used)
            .map(|&block| block.size)
            .sum()
    }
}
