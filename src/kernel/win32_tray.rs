#[derive(Copy, Clone)]
pub struct TrayIcon {
    pub used: bool,
    pub id: u32,
    pub visible: bool,
}

pub struct TrayTable {
    icons: [TrayIcon; 8],
}

impl TrayTable {
    pub const fn new() -> Self {
        TrayTable {
            icons: [TrayIcon { used: false, id: 0, visible: false }; 8],
        }
    }

    pub fn add(&mut self, id: u32) -> bool {
        for icon in self.icons.iter_mut() {
            if !icon.used {
                icon.used = true;
                icon.id = id;
                icon.visible = true;
                return true;
            }
        }
        false
    }

    pub fn remove(&mut self, id: u32) -> bool {
        for icon in self.icons.iter_mut() {
            if icon.used && icon.id == id {
                icon.used = false;
                icon.id = 0;
                icon.visible = false;
                return true;
            }
        }
        false
    }
}
