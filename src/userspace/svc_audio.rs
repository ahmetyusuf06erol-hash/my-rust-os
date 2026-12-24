pub struct AudioSvc {
    pub master: u8,
    pub muted: bool,
    pub app_vols: [u8; 4],
}

impl AudioSvc {
    pub const fn new() -> Self {
        AudioSvc {
            master: 100,
            muted: false,
            app_vols: [50, 50, 50, 50],
        }
    }

    pub fn effective_vol(&self, app_idx: usize) -> u8 {
        if self.muted || app_idx >= self.app_vols.len() {
            0
        } else {
            (self.app_vols[app_idx] as u16 * self.master as u16 / 100) as u8
        }
    }
}
