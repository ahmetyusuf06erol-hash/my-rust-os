#[derive(Copy, Clone, PartialEq, Eq)]
pub enum GdiKind {
    Brush,
    Pen,
    Font,
}

#[derive(Copy, Clone)]
pub struct GdiObj {
    pub used: bool,
    pub handle: u32,
    pub kind: GdiKind,
    pub color: u32,
}

pub struct GdiTable {
    objs: [GdiObj; 16],
    next_h: u32,
}

impl GdiTable {
    pub const fn new() -> Self {
        GdiTable {
            objs: [GdiObj { used: false, handle: 0, kind: GdiKind::Brush, color: 0 }; 16],
            next_h: 1,
        }
    }

    pub fn create_solid_brush(&mut self, color: u32) -> u32 {
        for obj in &mut self.objs {
            if !obj.used {
                obj.used = true;
                obj.handle = self.next_h;
                obj.kind = GdiKind::Brush;
                obj.color = color;
                self.next_h += 1;
                return obj.handle;
            }
        }
        0
    }

    pub fn get_color(&self, handle: u32) -> Option<u32> {
        for obj in &self.objs {
            if obj.used && obj.handle == handle {
                return Some(obj.color);
            }
        }
        None
    }

    pub fn delete_object(&mut self, handle: u32) -> bool {
        for obj in &mut self.objs {
            if obj.used && obj.handle == handle {
                obj.used = false;
                return true;
            }
        }
        false
    }
}
