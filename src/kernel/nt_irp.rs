pub const IRP_MJ_CREATE: u8 = 0;
pub const IRP_MJ_READ: u8 = 3;
pub const IRP_MJ_WRITE: u8 = 4;

#[derive(Copy, Clone)]
pub struct Irp {
    pub major: u8,
    pub status: u32,
    pub info: usize,
    pub completed: bool,
}

impl Irp {
    pub const fn new(major: u8) -> Self {
        Irp {
            major,
            status: 0,
            info: 0,
            completed: false,
        }
    }

    pub fn complete(&mut self, status: u32, info: usize) {
        self.status = status;
        self.info = info;
        self.completed = true;
    }
}
