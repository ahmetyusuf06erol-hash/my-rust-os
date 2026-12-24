#[derive(Copy, Clone)]
pub struct Rect2D {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect2D {
    pub const fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }

    pub const fn intersects(&self, o: &Rect2D) -> bool {
        self.x < o.x + o.w && self.x + self.w > o.x && self.y < o.y + o.h && self.y + self.h > o.y
    }
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum ResizeEdge {
    None,
    Left,
    Right,
    Top,
    Bottom,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

pub fn hit_resize_edge(r: &Rect2D, px: i32, py: i32, border: i32) -> ResizeEdge {
    if px >= r.x - border && px < r.x {
        if py >= r.y - border && py < r.y + border {
            ResizeEdge::TopLeft
        } else if py >= r.y + r.h - border && py < r.y + r.h {
            ResizeEdge::BottomLeft
        } else {
            ResizeEdge::Left
        }
    } else if px >= r.x + r.w - border && px < r.x + r.w {
        if py >= r.y - border && py < r.y + border {
            ResizeEdge::TopRight
        } else if py >= r.y + r.h - border && py < r.y + r.h {
            ResizeEdge::BottomRight
        } else {
            ResizeEdge::Right
        }
    } else if py >= r.y - border && py < r.y {
        ResizeEdge::Top
    } else if py >= r.y + r.h - border && py < r.y + r.h {
        ResizeEdge::Bottom
    } else {
        ResizeEdge::None
    }
}
