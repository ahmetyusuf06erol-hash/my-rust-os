#[derive(Copy, Clone, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
    Glass,
}

#[derive(Copy, Clone)]
pub struct ThemeColors {
    pub bg_top: u32,
    pub bg_bot: u32,
    pub panel_bg: u32,
    pub panel_alpha: u8,
    pub win_bg: u32,
    pub win_alpha: u8,
    pub border: u32,
    pub text: u32,
    pub text_dim: u32,
    pub accent: u32,
    pub icon_fg: u32,
}

pub const fn palette(mode: ThemeMode) -> ThemeColors {
    match mode {
        ThemeMode::Dark => ThemeColors {
            bg_top: 0x090D18,
            bg_bot: 0x13192B,
            panel_bg: 0x111726,
            panel_alpha: 235,
            win_bg: 0x161D30,
            win_alpha: 245,
            border: 0x334155,
            text: 0xF1F5F9,
            text_dim: 0x94A3B8,
            accent: 0x38BDF8,
            icon_fg: 0xE2E8F0,
        },
        ThemeMode::Light => ThemeColors {
            bg_top: 0xE8EFF8,
            bg_bot: 0xD3DFEF,
            panel_bg: 0xF8FAFC,
            panel_alpha: 220,
            win_bg: 0xFFFFFF,
            win_alpha: 235,
            border: 0xCBD5E1,
            text: 0x0F172A,
            text_dim: 0x475569,
            accent: 0x2563EB,
            icon_fg: 0x1E293B,
        },
        ThemeMode::Glass => ThemeColors {
            bg_top: 0x0B1024,
            bg_bot: 0x1A1B41,
            panel_bg: 0x0D1326,
            panel_alpha: 178,
            win_bg: 0x10172D,
            win_alpha: 196,
            border: 0x94A3B8,
            text: 0xF8FAFC,
            text_dim: 0x94A3B8,
            accent: 0x38BDF8,
            icon_fg: 0xF8FAFC,
        },
    }
}

pub const fn next_mode(mode: ThemeMode) -> ThemeMode {
    match mode {
        ThemeMode::Dark => ThemeMode::Light,
        ThemeMode::Light => ThemeMode::Glass,
        ThemeMode::Glass => ThemeMode::Dark,
    }
}
