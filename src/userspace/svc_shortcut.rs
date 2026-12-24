#[derive(Copy, Clone, PartialEq, Eq)]
pub enum ShortcutAction {
    None,
    Spotlight,
    SwitchWindow,
    TaskManager,
    LockScreen,
    ToggleTheme,
}

pub const fn resolve_shortcut(ctrl: bool, alt: bool, shift: bool, key: u8) -> ShortcutAction {
    match (ctrl, alt, shift, key) {
        (true, true, false, b'S') => ShortcutAction::Spotlight,
        (true, true, false, b'W') => ShortcutAction::SwitchWindow,
        (true, true, false, b'T') => ShortcutAction::TaskManager,
        (true, true, false, b'L') => ShortcutAction::LockScreen,
        _ => ShortcutAction::None,
    }
}
