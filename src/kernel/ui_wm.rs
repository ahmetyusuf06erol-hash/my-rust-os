// AuroraOS 2.1 Multi-Window Manager (6 Apps + True Z-Order Stacking!)

pub const WIN_COUNT: usize = 6;

#[derive(Copy, Clone)]
pub struct DesktopWin {
    pub open: bool,
    pub focused: bool,
    pub maximized: bool,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

pub struct WindowManager {
    pub wins: [DesktopWin; WIN_COUNT],
    pub z_order: [usize; WIN_COUNT], // bottom -> top
}

impl WindowManager {
    pub const fn new() -> Self {
        Self {
            wins: [
                // 0: Interactive Desktop Terminal
                DesktopWin { open: false, focused: false, maximized: false, x: 140, y: 70, w: 560, h: 340 },
                // 1: Bu Bilgisayar — Real UEFI BlockIO & FAT32 Explorer
                DesktopWin { open: true, focused: true, maximized: false, x: 146, y: 56, w: 560, h: 336 },
                // 2: Sistem Izleyici — Real UEFI MemoryMap & CPUID Telemetry
                DesktopWin { open: true, focused: false, maximized: false, x: 640, y: 288, w: 500, h: 324 },
                // 3: Hesap Makinesi
                DesktopWin { open: false, focused: false, maximized: false, x: 760, y: 76, w: 296, h: 360 },
                // 4: Notlar, Donanim Ozeti & Paint Studio
                DesktopWin { open: false, focused: false, maximized: false, x: 230, y: 108, w: 530, h: 320 },
                // 5: Kisisellestir & Ayarlar
                DesktopWin { open: false, focused: false, maximized: false, x: 380, y: 110, w: 470, h: 346 },
            ],
            z_order: [0, 3, 4, 5, 2, 1],
        }
    }

    pub fn bring_to_front(&mut self, idx: usize) {
        if idx >= WIN_COUNT {
            return;
        }
        let mut pos = 0usize;
        for i in 0..WIN_COUNT {
            if self.z_order[i] == idx {
                pos = i;
                break;
            }
        }
        for i in pos..(WIN_COUNT - 1) {
            self.z_order[i] = self.z_order[i + 1];
        }
        self.z_order[WIN_COUNT - 1] = idx;
        for i in 0..WIN_COUNT {
            self.wins[i].focused = i == idx;
        }
    }

    pub fn open_and_focus(&mut self, idx: usize) {
        if idx >= WIN_COUNT {
            return;
        }
        self.wins[idx].open = true;
        self.bring_to_front(idx);
    }

    pub fn close(&mut self, idx: usize) {
        if idx >= WIN_COUNT {
            return;
        }
        self.wins[idx].open = false;
        self.wins[idx].focused = false;
        // Focus highest remaining open window
        for k in (0..WIN_COUNT).rev() {
            let wi = self.z_order[k];
            if self.wins[wi].open {
                self.wins[wi].focused = true;
                break;
            }
        }
    }

    pub fn toggle_max(&mut self, idx: usize) {
        if idx < WIN_COUNT {
            self.wins[idx].maximized = !self.wins[idx].maximized;
            self.bring_to_front(idx);
        }
    }

    pub fn move_by(&mut self, idx: usize, dx: i32, dy: i32) {
        if idx < WIN_COUNT {
            self.wins[idx].x = (self.wins[idx].x + dx).clamp(0, 1180);
            self.wins[idx].y = (self.wins[idx].y + dy).clamp(40, 680);
        }
    }

    pub fn resize_by(&mut self, idx: usize, dw: i32, dh: i32) {
        if idx < WIN_COUNT {
            self.wins[idx].w = (self.wins[idx].w + dw).clamp(260, 1160);
            self.wins[idx].h = (self.wins[idx].h + dh).clamp(200, 620);
        }
    }

    pub fn top_focused(&self) -> Option<usize> {
        for k in (0..WIN_COUNT).rev() {
            let wi = self.z_order[k];
            if self.wins[wi].open && self.wins[wi].focused {
                return Some(wi);
            }
        }
        None
    }
}
