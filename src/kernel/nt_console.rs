pub const FG_BLUE: u16 = 0x0001;
pub const FG_GREEN: u16 = 0x0002;
pub const FG_RED: u16 = 0x0004;
pub const FG_INTENSITY: u16 = 0x0008;
pub const FG_WHITE: u16 = FG_BLUE | FG_GREEN | FG_RED;

pub struct ConsoleState {
    pub cols: u16,
    pub rows: u16,
    pub cursor_x: u16,
    pub cursor_y: u16,
    pub attr: u16,
}

impl ConsoleState {
    pub const fn new(cols: u16, rows: u16) -> Self {
        ConsoleState {
            cols,
            rows,
            cursor_x: 0,
            cursor_y: 0,
            attr: FG_WHITE,
        }
    }

    pub fn set_cursor(&mut self, x: u16, y: u16) {
        self.cursor_x = x;
        self.cursor_y = y;
    }

    pub fn advance(&mut self) {
        self.cursor_x += 1;
        if self.cursor_x >= self.cols {
            self.cursor_x = 0;
            self.cursor_y += 1;
            if self.cursor_y >= self.rows {
                self.cursor_y = 0;
            }
        }
    }

    pub fn set_attr(&mut self, attr: u16) {
        self.attr = attr;
    }
}
