#[derive(Copy, Clone)]
pub struct WinMsg {
    pub hwnd: u64,
    pub msg: u32,
    pub wparam: u64,
    pub lparam: u64,
}

pub const WM_NULL: u32 = 0;
pub const WM_CREATE: u32 = 1;
pub const WM_DESTROY: u32 = 2;
pub const WM_PAINT: u32 = 0x0F;
pub const WM_QUIT: u32 = 0x12;
pub const WM_KEYDOWN: u32 = 0x100;

pub struct MsgQueue {
    buf: [WinMsg; 32],
    head: usize,
    tail: usize,
    len: usize,
}

impl MsgQueue {
    pub const fn new() -> Self {
        MsgQueue {
            buf: [WinMsg { hwnd: 0, msg: 0, wparam: 0, lparam: 0 }; 32],
            head: 0,
            tail: 0,
            len: 0,
        }
    }

    pub fn post(&mut self, m: WinMsg) -> bool {
        if self.len == self.buf.len() {
            return false;
        }
        self.buf[self.tail] = m;
        self.tail = (self.tail + 1) % self.buf.len();
        self.len += 1;
        true
    }

    pub fn pop(&mut self) -> Option<WinMsg> {
        if self.len == 0 {
            return None;
        }
        let msg = self.buf[self.head];
        self.head = (self.head + 1) % self.buf.len();
        self.len -= 1;
        Some(msg)
    }

    pub fn len(&self) -> usize {
        self.len
    }
}
