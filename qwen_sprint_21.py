import json
import os
import time
import urllib.request

OLLAMA_URL = "http://127.0.0.1:11434/api/chat"
MODEL = "qwen2.5-coder:14b-instruct-q3_K_M"
ROOT = r"C:\Users\Ahmet\.gemini\antigravity\scratch\my-rust-os"

SYS = (
    "You are a senior Rust no_std x86_64 OS engineer building AuroraOS 2.1. "
    "Return ONLY raw Rust code (no markdown fences, no explanations, no std, no alloc, no inline asm). "
    "Use core:: only. Keep every file clean (30-65 lines), idiomatic, and guaranteed to compile in Rust 2021 no_std with 0 warnings."
)

TASKS = [
    ("src/kernel/ui_wallpapers.rs",
     "Write a Rust no_std Wallpaper preset enum: #[derive(Copy, Clone, PartialEq, Eq)] pub enum WallpaperId { Aurora, Sunset, Frost, Obsidian }. "
     "Implement pub const fn next_wallpaper(w: WallpaperId) -> WallpaperId and pub fn wallpaper_name(w: WallpaperId) -> &'static str."),
    ("src/kernel/ui_dock_labels.rs",
     "Write a Rust no_std Dock tooltip label helper: pub fn dock_label(idx: usize) -> &'static str "
     "(0=>'Terminal', 1=>'Files', 2=>'Monitor', 3=>'Calculator', 4=>'Notepad', 5=>'Settings', 6=>'Theme', _=>'Shell')."),
    ("src/userspace/app_notes_ui.rs",
     "Write a Rust no_std multi-line Notepad buffer (6 lines x 44 ASCII bytes): "
     "pub struct MultiNotes { pub lines: [[u8; 44]; 6], pub lens: [usize; 6], pub cur_line: usize }. "
     "Implement pub const fn new() -> Self, pub fn push_char(&mut self, b: u8), pub fn newline(&mut self), pub fn backspace(&mut self), "
     "pub fn line_str(&self, row: usize) -> &str (using core::str::from_utf8), pub fn total_chars(&self) -> usize."),
    ("src/userspace/app_settings_ui.rs",
     "Write a Rust no_std Interactive Settings state: "
     "pub struct SettingsUi { pub blur_enabled: bool, pub volume: u8, pub show_fps: bool, pub auto_snap: bool }. "
     "Implement pub const fn defaults() -> Self (blur=true, vol=75, show_fps=true, auto_snap=true), "
     "pub fn toggle_blur(&mut self), pub fn vol_up(&mut self), pub fn vol_down(&mut self), pub fn toggle_snap(&mut self)."),
    ("src/userspace/app_term_exec.rs",
     "Write a Rust no_std Desktop Terminal history ring (6 lines x 48 bytes) + input line (36 bytes): "
     "pub struct DeskTerm { pub hist: [[u8; 48]; 6], pub hlens: [usize; 6], pub input: [u8; 36], pub ilen: usize }. "
     "Implement pub const fn new() -> Self, pub fn push_line(&mut self, s: &str) (shifts lines 0..5 up and writes to row 5), "
     "pub fn push_char(&mut self, b: u8), pub fn backspace(&mut self), pub fn clear_input(&mut self), "
     "pub fn input_str(&self) -> &str, pub fn hist_str(&self, row: usize) -> &str."),
    ("src/kernel/net_loopback.rs",
     "Write a Rust no_std in-kernel 127.0.0.1 Loopback Packet Ring (8 slots x 64 bytes) for local AI/MCP IPC: "
     "#[derive(Copy, Clone)] pub struct LoopPacket { pub used: bool, pub dst_port: u16, pub len: usize, pub data: [u8; 64] }. "
     "pub struct LoopbackNet { pkts: [LoopPacket; 8] } with pub const fn new() -> Self, "
     "pub fn send(&mut self, dst_port: u16, payload: &[u8]) -> bool, pub fn recv(&mut self, port: u16, out: &mut [u8]) -> usize."),
    ("src/kernel/ai_agent_exec.rs",
     "Write a Rust no_std Local AI Agent Tool Dispatcher enum & matcher: "
     "#[derive(Copy, Clone, PartialEq, Eq)] pub enum AgentIntent { SysStatus, RunWin64, RunWow64, SwitchTheme, OpenCalc, Unknown }. "
     "Implement pub fn classify_intent(prompt: &str) -> AgentIntent (case-insensitive ASCII check using eq_ignore_ascii_case or simple byte match) "
     "and pub fn intent_reply(i: AgentIntent) -> &'static str."),
    ("src/kernel/win32_user32_real.rs",
     "Write a Rust no_std Win32 user32.dll extern \"win64\" runtime helpers: "
     "pub extern \"win64\" fn u32_get_system_metrics(index: i32) -> i32 (0=>1024, 1=>768, _=>0) "
     "and pub extern \"win64\" fn u32_message_beep(_kind: u32) -> u32 (returns 1)."),
    ("src/kernel/win32_gdi_real.rs",
     "Write a Rust no_std Win32 gdi32.dll extern \"win64\" brush/color handle helpers: "
     "pub extern \"win64\" fn gdi_create_solid_brush(colorref: u32) -> u64 (returns 0x00BB_0000_0000_0000 | (colorref as u64 & 0x00FF_FFFF)) "
     "and pub extern \"win64\" fn gdi_delete_object(_h: u64) -> u32 (returns 1)."),
    ("src/kernel/win32_fs_real.rs",
     "Write a Rust no_std Win32 File Handle table for CreateFileA/ReadFile/CloseHandle: "
     "#[derive(Copy, Clone)] pub struct WinFileSlot { pub used: bool, pub handle: u64, pub size: u32, pub pos: u32 }. "
     "pub struct WinFileTable { slots: [WinFileSlot; 8], next_h: u64 } with pub const fn new() -> Self (next_h=0x100), "
     "pub fn open(&mut self, size: u32) -> u64, pub fn close(&mut self, h: u64) -> bool, pub fn get_size(&self, h: u64) -> u32."),
    ("src/kernel/ui_ctx_menu.rs",
     "Write a Rust no_std Desktop Right-Click Context Menu layout & hit-test: "
     "pub const CTX_ITEMS: usize = 6; pub const CTX_W: i32 = 156; pub const CTX_ITEM_H: i32 = 26; "
     "pub struct DeskCtxMenu { pub open: bool, pub x: i32, pub y: i32 } with pub const fn new() -> Self, "
     "pub fn show(&mut self, x: i32, y: i32, sw: i32, sh: i32), pub fn hide(&mut self), "
     "pub fn hit_item(&self, mx: i32, my: i32) -> Option<usize>, pub fn item_label(idx: usize) -> &'static str."),
    ("src/kernel/ui_widgets.rs",
     "Write a Rust no_std UI Widget geometry helpers: "
     "pub const fn center_text_x(box_x: usize, box_w: usize, text_len: usize) -> usize, "
     "pub const fn pct_width(total_w: usize, pct: u8) -> usize (clamps pct <= 100), "
     "pub const fn point_in_rect(px: i32, py: i32, rx: i32, ry: i32, rw: i32, rh: i32) -> bool."),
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
    print(f"[Qwen 2.1] Starting 12-module integrated OS+UI sprint on {MODEL}...", flush=True)
    for idx, (rel_path, prompt) in enumerate(TASKS, 1):
        ts = time.time()
        payload = json.dumps({
            "model": MODEL,
            "stream": False,
            "options": {"num_predict": 700, "temperature": 0.12},
            "messages": [
                {"role": "system", "content": SYS},
                {"role": "user", "content": prompt},
            ],
        }).encode("utf-8")
        req = urllib.request.Request(
            OLLAMA_URL, data=payload, headers={"Content-Type": "application/json"}, method="POST"
        )
        with urllib.request.urlopen(req, timeout=120) as resp:
            code = strip_fences(json.loads(resp.read().decode("utf-8"))["message"]["content"])
        out_path = os.path.join(ROOT, rel_path.replace("/", os.sep))
        with open(out_path, "w", encoding="utf-8") as f:
            f.write(code)
        print(f"  [{idx:02d}/12] {rel_path} ({len(code)}B) in {time.time()-ts:.2f}s", flush=True)
    print(f"[Qwen 2.1] ALL 12 MODULES COMPLETE in {time.time()-t0:.2f}s!", flush=True)


if __name__ == "__main__":
    main()

