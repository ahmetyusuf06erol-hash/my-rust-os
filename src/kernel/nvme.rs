pub const NVME_CLASS: u8 = 0x01;
pub const NVME_SUBCLASS: u8 = 0x08;
pub const NVME_PROGIF: u8 = 0x02;

pub const fn is_nvme(class: u8, subclass: u8, progif: u8) -> bool {
    class == NVME_CLASS && subclass == NVME_SUBCLASS && progif == NVME_PROGIF
}

#[derive(Copy, Clone)]
pub struct NvmeQueue {
    pub sq_tail: u16,
    pub cq_head: u16,
    pub depth: u16,
}

impl NvmeQueue {
    pub const fn new(depth: u16) -> Self {
        NvmeQueue {
            sq_tail: 0,
            cq_head: 0,
            depth,
        }
    }

    pub fn next_tail(&mut self) -> u16 {
        let next = self.sq_tail.wrapping_add(1);
        self.sq_tail = next;
        next
    }
}
