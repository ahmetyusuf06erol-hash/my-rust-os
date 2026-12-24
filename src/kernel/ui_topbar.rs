pub const TOPBAR_H: i32 = 38;

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum TopBarHit {
    None,
    Brand,
    Workspace(u8),
    Clock,
    ThemeBtn,
    ExitShell,
}

pub fn hit_topbar(screen_w: i32, mx: i32, my: i32) -> TopBarHit {
    if my < 4 || my >= TOPBAR_H {
        return TopBarHit::None;
    }
    if mx >= 16 && mx < 110 {
        TopBarHit::Brand
    } else if mx >= 116 && mx < 142 {
        TopBarHit::Workspace(0)
    } else if mx >= 142 && mx < 170 {
        TopBarHit::Workspace(1)
    } else if mx >= screen_w / 2 - 70 && mx <= screen_w / 2 + 70 {
        TopBarHit::Clock
    } else if mx >= screen_w - 156 && mx < screen_w - 84 {
        TopBarHit::ThemeBtn
    } else if mx >= screen_w - 82 && mx <= screen_w - 14 {
        TopBarHit::ExitShell
    } else {
        TopBarHit::None
    }
}
