#[derive(Copy, Clone, PartialEq, Eq)]
pub enum WallpaperId {
    Aurora,
    Sunset,
    Frost,
    Obsidian,
}

pub const fn next_wallpaper(w: WallpaperId) -> WallpaperId {
    match w {
        WallpaperId::Aurora => WallpaperId::Sunset,
        WallpaperId::Sunset => WallpaperId::Frost,
        WallpaperId::Frost => WallpaperId::Obsidian,
        WallpaperId::Obsidian => WallpaperId::Aurora,
    }
}

pub fn wallpaper_name(w: WallpaperId) -> &'static str {
    match w {
        WallpaperId::Aurora => "Aurora Night",
        WallpaperId::Sunset => "Cyber Sunset",
        WallpaperId::Frost => "Nordic Frost",
        WallpaperId::Obsidian => "Obsidian Gold",
    }
}
