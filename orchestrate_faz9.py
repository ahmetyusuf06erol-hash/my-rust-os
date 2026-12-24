import json
import os
import time
import urllib.request

OLLAMA_URL = "http://127.0.0.1:11434/api/chat"
MODEL = "qwen2.5-coder:14b-instruct-q3_K_M"
OUT_DIR = r"C:\Users\Ahmet\.gemini\antigravity\scratch\my-rust-os\src\kernel"

SYS = (
    "You are a Rust no_std x86_64 OS GUI engineer. "
    "Return ONLY raw Rust code (no markdown fences, no explanations, no std imports, no alloc). "
    "Use core:: only. Keep every file concise (25-65 lines), clean, idiomatic, and guaranteed to compile in Rust 2021 no_std."
)

TASKS = [
    (
        "ui_theme.rs",
        "Write a Rust no_std AuroraOS 3-mode theme module: "
        "#[derive(Copy, Clone, PartialEq, Eq)] pub enum ThemeMode { Dark, Light, Glass } "
        "#[derive(Copy, Clone)] pub struct ThemeColors { pub bg_top: u32, pub bg_bot: u32, pub panel_bg: u32, pub panel_alpha: u8, pub win_bg: u32, pub win_alpha: u8, pub border: u32, pub text: u32, pub text_dim: u32, pub accent: u32, pub icon_fg: u32 }. "
        "Implement pub const fn palette(mode: ThemeMode) -> ThemeColors with tasteful RGB hex colors for Dark, Light, and Glass (frosted translucent), "
        "and pub const fn next_mode(mode: ThemeMode) -> ThemeMode cycling Dark->Light->Glass->Dark."
    ),
    (
        "ui_blend.rs",
        "Write a Rust no_std fast RGB alpha blending module (0x00RRGGBB format): "
        "pub const fn blend_rgb(dst: u32, src: u32, alpha: u8) -> u32 (using u32 math, no floats, alpha 0=dst, 255=src), "
        "pub const fn lerp_rgb(a: u32, b: u32, t: u8) -> u32, "
        "and pub const fn dim_rgb(rgb: u32, factor: u8) -> u32."
    ),
    (
        "ui_hit.rs",
        "Write a Rust no_std 2D UI geometry and hit-test module: "
        "#[derive(Copy, Clone)] pub struct Rect2D { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }. "
        "Implement pub const fn contains(&self, px: i32, py: i32) -> bool, "
        "pub const fn intersects(&self, o: &Rect2D) -> bool, "
        "#[derive(Copy, Clone, PartialEq, Eq)] pub enum ResizeEdge { None, Left, Right, Top, Bottom, BottomRight }, "
        "and pub fn hit_resize_edge(r: &Rect2D, px: i32, py: i32, border: i32) -> ResizeEdge."
    ),
    (
        "ui_dock.rs",
        "Write a Rust no_std macOS-style bottom Dock layout calculator: "
        "pub const DOCK_ITEMS: usize = 6; pub const DOCK_ICON_SIZE: i32 = 40; pub const DOCK_GAP: i32 = 12; pub const DOCK_PAD: i32 = 14; "
        "pub fn dock_bounds(screen_w: i32, screen_h: i32) -> (i32, i32, i32, i32) (centered near bottom, 14px margin), "
        "pub fn dock_item_rect(screen_w: i32, screen_h: i32, idx: usize) -> (i32, i32, i32, i32), "
        "and pub fn hit_dock_item(screen_w: i32, screen_h: i32, mx: i32, my: i32) -> Option<usize>."
    ),
    (
        "ui_topbar.rs",
        "Write a Rust no_std Linux Waybar-style top bar hit-tester: "
        "pub const TOPBAR_H: i32 = 30; "
        "#[derive(Copy, Clone, PartialEq, Eq)] pub enum TopBarHit { None, Brand, ThemeBtn, ExitShell }. "
        "Implement pub fn hit_topbar(screen_w: i32, mx: i32, my: i32) -> TopBarHit "
        "(my < TOPBAR_H: mx < 120 -> Brand, mx >= screen_w - 190 && mx < screen_w - 95 -> ThemeBtn, mx >= screen_w - 95 -> ExitShell, else None)."
    ),
    (
        "ui_wm.rs",
        "Write a Rust no_std desktop Window Manager for 4 windows: "
        "#[derive(Copy, Clone)] pub struct DesktopWin { pub open: bool, pub focused: bool, pub maximized: bool, pub x: i32, pub y: i32, pub w: i32, pub h: i32 }. "
        "pub struct WindowManager { pub wins: [DesktopWin; 4] }. "
        "Implement pub const fn new() -> Self (win 0 open & focused at 140,64,520,320; win 1 closed at 220,100,460,280; win 2 closed at 180,90,480,300; win 3 closed at 260,120,420,260), "
        "pub fn open_and_focus(&mut self, idx: usize), pub fn close(&mut self, idx: usize), pub fn toggle_max(&mut self, idx: usize), "
        "pub fn move_by(&mut self, idx: usize, dx: i32, dy: i32)."
    ),
    (
        "ui_icons.rs",
        "Write a Rust no_std minimalist 16x16 1-bit monochrome icon bitmap table (each icon is [u16; 16], MSB is left pixel): "
        "pub const ICON_TERMINAL: [u16; 16] (clean >_ prompt inside rounded frame), "
        "pub const ICON_FILES: [u16; 16] (clean minimalist folder outline), "
        "pub const ICON_WINAPP: [u16; 16] (clean 4-pane window grid), "
        "pub const ICON_SYSTEM: [u16; 16] (clean pulse/gauge frame), "
        "pub const ICON_THEME: [u16; 16] (clean half-moon/sun circle), "
        "pub const ICON_SHELL: [u16; 16] (clean power/exit icon). "
        "Add pub fn get_icon(idx: usize) -> &'static [u16; 16]."
    ),
    (
        "ui_cursor.rs",
        "Write a Rust no_std 12x16 clean arrow mouse cursor bitmap: "
        "pub const CURSOR_W: usize = 12; pub const CURSOR_H: usize = 16; "
        "pub const CURSOR_OUTLINE: [u16; 16] (black border mask, bit 11 is x=0), "
        "pub const CURSOR_FILL: [u16; 16] (white interior fill, bit 11 is x=0)."
    ),
    (
        "ui_desktop_icons.rs",
        "Write a Rust no_std Windows-style left desktop shortcut grid: "
        "pub const SHORTCUT_COUNT: usize = 4; "
        "pub fn shortcut_rect(idx: usize) -> (i32, i32, i32, i32) (x=18, y=46 + idx*74, w=88, h=64), "
        "pub fn shortcut_label(idx: usize) -> &'static str (0=>'HELLO64', 1=>'HELLO32', 2=>'DLLAPP64', 3=>'MSGBOX64', _=>'APP'), "
        "pub fn hit_shortcut(mx: i32, my: i32) -> Option<usize>."
    ),
    (
        "ui_anim.rs",
        "Write a Rust no_std integer animation easing helper: "
        "pub const fn ease_out_quad(t: u32, max: u32) -> u32 (returns 0..=max), "
        "pub const fn lerp_i32(a: i32, b: i32, num: i32, den: i32) -> i32 (safe against den==0), "
        "pub const fn clamp_i32(v: i32, lo: i32, hi: i32) -> i32."
    ),
    (
        "ui_notify.rs",
        "Write a Rust no_std toast notification state: "
        "pub struct ToastState { pub active: bool, pub ttl: u32, pub code: u8 }. "
        "Implement pub const fn new() -> Self, pub fn show(&mut self, code: u8, ttl: u32), "
        "pub fn tick(&mut self), pub fn label(&self) -> &'static str (0=>'', 1=>'Theme Switched', 2=>'Win64 App Executed', 3=>'WoW64 32-bit Executed', _=>'AuroraOS Ready')."
    ),
    (
        "ui_line_input.rs",
        "Write a Rust no_std GUI text input buffer: "
        "pub struct GuiLineInput { buf: [u8; 48], len: usize }. "
        "Implement pub const fn new() -> Self, pub fn push(&mut self, b: u8), "
        "pub fn pop(&mut self), pub fn clear(&mut self), pub fn as_str(&self) -> &str (using core::str::from_utf8)."
    ),
]


def strip_fences(text: str) -> str:
    s = text.strip()
    if s.startswith("```"):
        lines = s.splitlines()
        if lines and lines[0].startswith("```"):
            lines = lines[1:]
        if lines and lines[-1].strip().startswith("```"):
            lines = lines[:-1]
        s = "\n".join(lines).strip()
    return s + "\n"


def main():
    t0 = time.time()
    print(f"[Qwen Faz 9] Starting 12-module GUI batch on {MODEL}...", flush=True)
    for idx, (fname, prompt) in enumerate(TASKS, 1):
        ts = time.time()
        payload = json.dumps({
            "model": MODEL,
            "stream": False,
            "options": {"num_predict": 700, "temperature": 0.15},
            "messages": [
                {"role": "system", "content": SYS},
                {"role": "user", "content": prompt},
            ],
        }).encode("utf-8")
        req = urllib.request.Request(
            OLLAMA_URL,
            data=payload,
            headers={"Content-Type": "application/json"},
            method="POST",
        )
        with urllib.request.urlopen(req, timeout=120) as resp:
            data = json.loads(resp.read().decode("utf-8"))
        code = strip_fences(data["message"]["content"])
        out_path = os.path.join(OUT_DIR, fname)
        with open(out_path, "w", encoding="utf-8") as f:
            f.write(code)
        print(f"  [{idx:02d}/12] {fname} ({len(code)} bytes) in {time.time()-ts:.2f}s", flush=True)
    print(f"[Qwen Faz 9] ALL 12 GUI MODULES COMPLETE in {time.time()-t0:.2f}s!", flush=True)


if __name__ == "__main__":
    main()

