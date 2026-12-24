#[derive(Copy, Clone)]
pub struct SgSegment {
    pub phys_addr: u64,
    pub len: u32,
}

pub struct SgList {
    segs: [SgSegment; 16],
    count: usize,
}

impl SgList {
    pub const fn new() -> Self {
        SgList {
            segs: [SgSegment { phys_addr: 0, len: 0 }; 16],
            count: 0,
        }
    }

    pub fn push(&mut self, phys: u64, len: u32) -> bool {
        if self.count < 16 {
            self.segs[self.count] = SgSegment { phys_addr: phys, len };
            self.count += 1;
            true
        } else {
            false
        }
    }

    pub fn total_bytes(&self) -> u64 {
        self.segs.iter().map(|s| s.len as u64).sum()
    }
}
