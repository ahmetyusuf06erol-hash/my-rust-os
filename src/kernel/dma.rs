pub const FRAME_SIZE: usize = 4096;

pub struct FrameAllocator {
    bitmap: [u64; 64],
    total_frames: usize,
}

impl FrameAllocator {
    pub const fn new(total_frames: usize) -> Self {
        let clamped = if total_frames > 4096 { 4096 } else { total_frames };
        FrameAllocator {
            bitmap: [u64::MAX; 64],
            total_frames: clamped,
        }
    }

    pub fn alloc_frame(&mut self) -> Option<u64> {
        for i in 0..64 {
            let row = self.bitmap[i];
            if row != 0 {
                let bit = row.trailing_zeros() as usize;
                let frame_idx = i * 64 + bit;
                if frame_idx < self.total_frames {
                    self.bitmap[i] &= !(1u64 << bit);
                    return Some((frame_idx as u64) * (FRAME_SIZE as u64));
                }
            }
        }
        None
    }

    pub fn free_frame(&mut self, phys_addr: u64) {
        let frame_idx = (phys_addr / (FRAME_SIZE as u64)) as usize;
        if frame_idx < self.total_frames {
            let row = frame_idx / 64;
            let bit = frame_idx % 64;
            self.bitmap[row] |= 1u64 << bit;
        }
    }

    pub fn free_count(&self) -> usize {
        let mut count = 0usize;
        for idx in 0..self.total_frames {
            if (self.bitmap[idx / 64] & (1u64 << (idx % 64))) != 0 {
                count += 1;
            }
        }
        count
    }
}
