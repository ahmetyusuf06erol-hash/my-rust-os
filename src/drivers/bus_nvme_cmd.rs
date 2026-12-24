pub const NVME_OP_READ: u8 = 0x02;
pub const NVME_OP_WRITE: u8 = 0x01;

#[derive(Copy, Clone)]
pub struct NvmeSqe {
    pub opcode: u8,
    pub cid: u16,
    pub nsid: u32,
    pub prp1: u64,
    pub lba: u64,
    pub blocks: u16,
}

impl NvmeSqe {
    pub const fn read_cmd(cid: u16, prp1: u64, lba: u64, blocks: u16) -> Self {
        NvmeSqe {
            opcode: NVME_OP_READ,
            cid,
            nsid: 0,
            prp1,
            lba,
            blocks,
        }
    }
}
