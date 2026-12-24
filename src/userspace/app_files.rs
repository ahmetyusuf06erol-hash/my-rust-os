pub struct FileManager {
    pub selected: usize,
    pub count: usize,
    pub show_hidden: bool,
}

impl FileManager {
    pub const fn new(count: usize) -> Self {
        FileManager {
            selected: 0,
            count,
            show_hidden: false,
        }
    }

    pub fn move_up(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
        }
    }

    pub fn move_down(&mut self) {
        if self.selected < self.count - 1 {
            self.selected += 1;
        }
    }

    pub fn toggle_hidden(&mut self) {
        self.show_hidden = !self.show_hidden;
    }
}
