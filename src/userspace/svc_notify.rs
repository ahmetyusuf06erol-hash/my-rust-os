#[derive(Copy, Clone)]
pub struct NotifItem {
    pub used: bool,
    pub app_id: u8,
    pub code: u16,
}

pub struct NotifCenter {
    items: [NotifItem; 8],
    unread: usize,
}

impl NotifCenter {
    pub const fn new() -> Self {
        NotifCenter {
            items: [NotifItem { used: false, app_id: 0, code: 0 }; 8],
            unread: 0,
        }
    }

    pub fn push(&mut self, app_id: u8, code: u16) {
        for item in &mut self.items {
            if !item.used {
                item.used = true;
                item.app_id = app_id;
                item.code = code;
                self.unread += 1;
                return;
            }
        }
    }

    pub fn clear_unread(&mut self) {
        self.unread = 0;
    }

    pub fn unread_count(&self) -> usize {
        self.unread
    }
}
