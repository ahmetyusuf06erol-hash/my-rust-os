pub type Hwnd = u64;

#[derive(Copy, Clone)]
pub struct Win32Window {
    pub hwnd: Hwnd,
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
    pub visible: bool,
    pub title: [u8; 32],
    pub title_len: usize,
}

pub struct WindowTable {
    pub wins: [Option<Win32Window>; 16],
    pub next_hwnd: Hwnd,
}

impl WindowTable {
    pub const fn new() -> Self {
        WindowTable {
            wins: [None; 16],
            next_hwnd: 1,
        }
    }

    pub fn create_window(&mut self, title: &str, x: usize, y: usize, w: usize, h: usize) -> Option<Hwnd> {
        for i in 0..self.wins.len() {
            if self.wins[i].is_none() {
                let hwnd = self.next_hwnd;
                self.next_hwnd += 1;
                let mut title_bytes = [0u8; 32];
                title_bytes[..title.len()].copy_from_slice(title.as_bytes());
                let window = Win32Window {
                    hwnd,
                    x,
                    y,
                    w,
                    h,
                    visible: true,
                    title: title_bytes,
                    title_len: title.len(),
                };
                self.wins[i] = Some(window);
                return Some(hwnd);
            }
        }
        None
    }

    pub fn destroy_window(&mut self, hwnd: Hwnd) -> bool {
        for i in 0..self.wins.len() {
            if let Some(window) = &self.wins[i] {
                if window.hwnd == hwnd {
                    self.wins[i] = None;
                    return true;
                }
            }
        }
        false
    }

    pub fn count(&self) -> usize {
        self.wins.iter().filter(|w| w.is_some()).count()
    }
}
