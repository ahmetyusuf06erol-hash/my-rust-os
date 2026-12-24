// AuroraOS 2.1 Bare-Metal Hybrid Desktop Compositor
// 6 Live Interactive Apps + True Z-Order Stacking + Floating Dock Tooltips + Right-Click Context Menu
// 4 Procedural Aurora Wallpapers + Real Backbuffer Glass Blur + Dark/Light/Glass Modes

use crate::kernel::e1000_hw::{format_mac, NicInfo};
use crate::kernel::fb::Framebuffer;
use crate::kernel::font_big::{big_glyph, measure_big_str, BIG_H, BIG_W};
use crate::kernel::font_segoe::measure_aa_str;
use crate::kernel::hw_probe_uefi::{fmt_bytes, RealDirEntry, RealDiskInfo, RealMemStats};
use crate::kernel::icons_aa::{get_icon_aa, ICON_AA_SIZE};
use crate::kernel::mod_probe::{discover_live_modules, RecognizedModule};
use crate::kernel::mouse::MouseState;
use crate::kernel::rtc::read_rtc;
use crate::kernel::ui_ctx_menu::{DeskCtxMenu, CTX_ITEMS, CTX_ITEM_H, CTX_W};
use crate::kernel::ui_desktop_icons::{shortcut_label, shortcut_rect, SHORTCUT_COUNT};
use crate::kernel::ui_dock::{dock_bounds, dock_item_rect, DOCK_ITEMS};
use crate::kernel::ui_dock_labels::dock_label;
use crate::kernel::ui_notify::ToastState;
use crate::kernel::ui_theme::{palette, ThemeColors, ThemeMode};
use crate::kernel::ui_topbar::TOPBAR_H;
use crate::kernel::ui_wallpapers::WallpaperId;
use crate::kernel::ui_wm::{WindowManager, WIN_COUNT};
use crate::kernel::win32_gui::{has_modal, modal_texts};
use crate::userspace::app_calc::{CalcOp, Calculator};
use crate::userspace::app_notes_ui::MultiNotes;
use crate::userspace::app_settings_ui::SettingsUi;
use crate::userspace::app_taskmgr::TaskManager;
use crate::userspace::app_term_exec::DeskTerm;

pub type DrawStrFn = fn(&mut Framebuffer, usize, usize, &str, u32);

pub const CALC_KEYS: [[&str; 4]; 5] = [
    ["C", "+/-", "%", "/"],
    ["7", "8", "9", "*"],
    ["4", "5", "6", "-"],
    ["1", "2", "3", "+"],
    ["0", "<", "00", "="],
];

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum ExplorerHit {
    Sidebar(usize),
    DriveCard(usize),
    DirUp,
    Entry(usize),
}

pub const ACCENT_SWATCHES: [u32; 8] = [
    0x38BDF8, // Cyan
    0xA855F7, // Violet
    0x34D399, // Emerald
    0xF43F5E, // Rose
    0xF59E0B, // Amber
    0x60A5FA, // Sky
    0x818CF8, // Indigo
    0x2DD4BF, // Mint
];

pub struct DesktopState {
    pub mode: ThemeMode,
    pub wall: WallpaperId,
    pub accent_idx: usize,
    pub wm: WindowManager,
    pub mouse: MouseState,
    pub toast: ToastState,
    pub calc: Calculator,
    pub notes: MultiNotes,
    pub settings: SettingsUi,
    pub term: DeskTerm,
    pub taskmgr: TaskManager,
    pub ctx_menu: DeskCtxMenu,
    pub spotlight_open: bool,
    pub quick_panel_open: bool,
    pub locked: bool,
    pub active_ws: u8,
    pub paint_mode: bool,
    pub paint_color: usize,
    pub paint_grid: [u32; 512], // 32x16 interactive pixel canvas!
    pub note_saved: bool,
    pub notes_tab: u8, // 0=Genel Notlar, 1=Canli Donanim Raporu, 2=Paint Studio
    pub sysmon_tab: u8, // 0=Performans Grafigi, 1=UEFI Bellek & Donanim
    pub frame_tick: u32,
    pub nic: NicInfo,
    pub mobo_name: &'static str,
    pub ram_mb: u32,
    pub mem: RealMemStats,
    pub cpu_brand: [u8; 48],
    pub cpu_brand_len: usize,
    pub cpu_cores: u32,
    pub cpu_load_pct: u8,
    pub cpu_hist: [u8; 20],
    pub ram_hist: [u8; 20],
    pub disks: [RealDiskInfo; 6],
    pub disk_count: usize,
    pub exp_sidebar: usize,
    pub exp_view: u8, // 0=Drives, 1=LiveDir, 2=RawDiskInspect, 3=FileInspect, 4=PciHardware
    pub exp_disk_idx: usize,
    pub exp_path: [u8; 64],
    pub exp_path_len: usize,
    pub exp_entries: [RealDirEntry; 16],
    pub exp_entry_count: usize,
    pub raw_disk_desc: &'static str,
    pub raw_disk_sig: u16,
    pub raw_disk_ptype: u8,
    pub insp_name: [u8; 32],
    pub insp_name_len: usize,
    pub insp_size: u64,
    pub insp_arch: &'static str,
    pub insp_sections: u16,
    pub insp_entry_rva: u32,
    pub exp_status: &'static str,
    pub ptr_badge: &'static str,
    pub last_exit: Option<u64>,
    pub pci_count: usize,
}

impl DesktopState {
    pub const fn new(screen_w: usize, screen_h: usize, pci_count: usize) -> Self {
        Self {
            mode: ThemeMode::Glass,
            wall: WallpaperId::Aurora,
            accent_idx: 0,
            wm: WindowManager::new(),
            mouse: MouseState::new(screen_w / 2, screen_h / 2),
            toast: ToastState::new(),
            calc: Calculator::new(),
            notes: MultiNotes::new(),
            settings: SettingsUi::defaults(),
            term: DeskTerm::new(),
            taskmgr: TaskManager::new(),
            ctx_menu: DeskCtxMenu::new(),
            spotlight_open: false,
            quick_panel_open: false,
            locked: false,
            active_ws: 0,
            paint_mode: false,
            paint_color: 0,
            paint_grid: [0u32; 512],
            note_saved: false,
            notes_tab: 0,
            sysmon_tab: 0,
            frame_tick: 0,
            nic: NicInfo::none(),
            mobo_name: "x86_64 UEFI Chipset",
            ram_mb: 0,
            mem: RealMemStats::empty(),
            cpu_brand: [0u8; 48],
            cpu_brand_len: 0,
            cpu_cores: 1,
            cpu_load_pct: 4,
            cpu_hist: [4u8; 20],
            ram_hist: [10u8; 20],
            disks: [RealDiskInfo::empty(); 6],
            disk_count: 0,
            exp_sidebar: 0,
            exp_view: 0,
            exp_disk_idx: 0,
            exp_path: [0u8; 64],
            exp_path_len: 0,
            exp_entries: [RealDirEntry::empty(); 16],
            exp_entry_count: 0,
            raw_disk_desc: "",
            raw_disk_sig: 0,
            raw_disk_ptype: 0,
            insp_name: [0u8; 32],
            insp_name_len: 0,
            insp_size: 0,
            insp_arch: "",
            insp_sections: 0,
            insp_entry_rva: 0,
            exp_status: "Surucu veya klasore tiklayarak gercek icerigi acin.",
            ptr_badge: "HWPS2",
            last_exit: None,
            pci_count,
        }
    }

    pub fn cpu_brand_str(&self) -> &str {
        if self.cpu_brand_len == 0 {
            "x86_64 Processor"
        } else {
            core::str::from_utf8(&self.cpu_brand[..self.cpu_brand_len]).unwrap_or("x86_64 Processor")
        }
    }

    pub fn exp_path_str(&self) -> &str {
        if self.exp_path_len == 0 {
            "\\"
        } else {
            core::str::from_utf8(&self.exp_path[..self.exp_path_len]).unwrap_or("\\")
        }
    }

    pub fn set_exp_path(&mut self, p: &str) {
        let bytes = p.as_bytes();
        let n = bytes.len().min(63);
        self.exp_path[..n].copy_from_slice(&bytes[..n]);
        self.exp_path_len = n;
    }

    pub fn push_telemetry(&mut self, cpu_pct: u8, ram_pct: u8) {
        self.cpu_load_pct = cpu_pct.clamp(1, 99);
        for i in 0..19 {
            self.cpu_hist[i] = self.cpu_hist[i + 1];
            self.ram_hist[i] = self.ram_hist[i + 1];
        }
        self.cpu_hist[19] = self.cpu_load_pct;
        self.ram_hist[19] = ram_pct.clamp(1, 99);
    }

    pub fn init_defaults(&mut self) {
        let _ = self.taskmgr.add_task(4, 1, 2048);
        let _ = self.taskmgr.add_task(100, 2, 4096);
        let _ = self.taskmgr.add_task(204, 0, 1024);
        let _ = self.taskmgr.add_task(308, 0, 1536);
        let rpct = self.mem.used_pct() as u8;
        self.ram_hist = [rpct; 20];
        self.term.push_line("AuroraOS 5.0 Bare-Metal Shell (Gercek Donanim)");
        self.term.push_line("Cmds: fetch | ram | mobo | nvidia | amd | net");
        self.term.push_line("      drv | mods | ping | diag | beep | lock");
        for &b in b"AuroraOS Notlar - klavyeyle dogrudan yazabilirsin!" {
            self.notes.push_char(b);
        }
        self.notes.newline();
    }
}

pub fn wall_to_idx(w: WallpaperId) -> u8 {
    match w {
        WallpaperId::Aurora => 0,
        WallpaperId::Sunset => 1,
        WallpaperId::Frost => 2,
        WallpaperId::Obsidian => 3,
    }
}

pub fn win_rect(st: &DesktopState, fb_w: usize, fb_h: usize, idx: usize) -> (usize, usize, usize, usize) {
    let win = st.wm.wins[idx];
    if win.maximized {
        (116, (TOPBAR_H + 8) as usize, fb_w.saturating_sub(130), fb_h.saturating_sub(122))
    } else {
        (
            win.x.max(0) as usize,
            win.y.max(TOPBAR_H + 4) as usize,
            win.w.max(220) as usize,
            win.h.max(160) as usize,
        )
    }
}

/// Hit-tests the clickable 5x4 Calculator keypad inside Window 3.
/// Returns: b'0'..=b'9', b'+', b'-', b'*', b'/', b'=', b'C', b'N' (+/-), b'%', b'B' (<), b'D' (00)
pub fn hit_calc_button(st: &DesktopState, fb_w: usize, fb_h: usize, mx: i32, my: i32) -> Option<u8> {
    if !st.wm.wins[3].open {
        return None;
    }
    let (wx, wy, ww, _) = win_rect(st, fb_w, fb_h, 3);
    let bx = (wx + 16) as i32;
    let by = (wy + 104) as i32;
    let grid_w = (ww.saturating_sub(32)) as i32;
    let bw = (grid_w - 18) / 4;
    let bh = 38i32;
    for r in 0..5i32 {
        for c in 0..4i32 {
            let x0 = bx + c * (bw + 6);
            let y0 = by + r * (bh + 6);
            if mx >= x0 && mx < x0 + bw && my >= y0 && my < y0 + bh {
                let lbl = CALC_KEYS[r as usize][c as usize];
                return Some(match lbl {
                    "+/-" => b'N',
                    "<" => b'B',
                    "00" => b'D',
                    _ => lbl.as_bytes()[0],
                });
            }
        }
    }
    None
}

/// Hit-tests EVERY interactive region of Window 1 ("Bu Bilgisayar"):
/// Sidebar items (0..=5), Drive cards (0..disk_count), [<- Geri] button, and Directory file/folder rows!
pub fn hit_explorer(st: &DesktopState, fb_w: usize, fb_h: usize, mx: i32, my: i32) -> Option<ExplorerHit> {
    if !st.wm.wins[1].open {
        return None;
    }
    let (wx, wy, ww, _) = win_rect(st, fb_w, fb_h, 1);
    let side_w = 126i32;
    // Left Sidebar clickable items:
    // 0: Bu Bilgisayar (wy+58), 1: Kok Dizin (wy+86), 2: Uygulamalar (wy+114), 3: EFI Boot (wy+142),
    // 4: PCI Donanim (wy+194), 5: Sistem Izleyici (wy+222)
    let side_ys = [58i32, 86, 114, 142, 194, 222];
    if mx >= (wx as i32 + 6) && mx < (wx as i32 + side_w - 4) {
        for (si, &sy) in side_ys.iter().enumerate() {
            let y0 = wy as i32 + sy;
            if my >= y0 && my < y0 + 25 {
                return Some(ExplorerHit::Sidebar(si));
            }
        }
    }

    let rx = (wx as i32) + side_w + 14;
    let rw = (ww as i32) - side_w - 28;
    if mx < rx || mx >= rx + rw {
        return None;
    }

    match st.exp_view {
        0 => {
            // Drive Cards (each 52px tall, gap 8px, starting at wy + 64)
            for di in 0..st.disk_count.min(4) {
                let dy = (wy as i32) + 64 + (di as i32) * 60;
                if my >= dy && my < dy + 52 {
                    return Some(ExplorerHit::DriveCard(di));
                }
            }
        }
        1 => {
            // Top [<- Geri] pill at (rx, wy+36, 78, 24)
            if mx >= rx && mx < rx + 82 && my >= (wy as i32 + 36) && my < (wy as i32 + 62) {
                return Some(ExplorerHit::DirUp);
            }
            // Directory entries (2-column grid of real files & folders starting at wy+68)
            let col_w = (rw - 8) / 2;
            for ei in 0..st.exp_entry_count.min(12) {
                let r = (ei / 2) as i32;
                let c = (ei % 2) as i32;
                let ex = rx + c * (col_w + 8);
                let ey = (wy as i32) + 68 + r * 36;
                if mx >= ex && mx < ex + col_w && my >= ey && my < ey + 32 {
                    return Some(ExplorerHit::Entry(ei));
                }
            }
        }
        2 | 3 => {
            // Raw Disk Inspector or PE File Inspector -> [<- Geri] button
            if mx >= rx && mx < rx + 110 && my >= (wy as i32 + 36) && my < (wy as i32 + 62) {
                return Some(ExplorerHit::DirUp);
            }
        }
        _ => {}
    }
    None
}

/// Hit-tests Window 2 ("Sistem Izleyici") top tabs: 0=Canli Performans, 1=UEFI Bellek & Donanim
pub fn hit_sysmon_tab(st: &DesktopState, fb_w: usize, fb_h: usize, mx: i32, my: i32) -> Option<u8> {
    if !st.wm.wins[2].open {
        return None;
    }
    let (wx, wy, _, _) = win_rect(st, fb_w, fb_h, 2);
    let bx = (wx + 16) as i32;
    let ty = (wy + 36) as i32;
    if my >= ty && my < ty + 24 {
        if mx >= bx && mx < bx + 136 {
            return Some(0);
        }
        if mx >= bx + 144 && mx < bx + 310 {
            return Some(1);
        }
    }
    None
}

/// Hit-tests interactive controls inside Window 5 (Kisisellestir):
/// 0=Dark, 1=Light, 2=Glass, 3..=6=Wallpaper Card 0..3, 7=Toggle Blur, 10..=17=Accent Swatch
pub fn hit_settings_btn(st: &DesktopState, fb_w: usize, fb_h: usize, mx: i32, my: i32) -> Option<usize> {
    if !st.wm.wins[5].open {
        return None;
    }
    let (wx, wy, ww, _) = win_rect(st, fb_w, fb_h, 5);
    let bx = (wx + 16) as i32;
    let bw = (ww.saturating_sub(32)) as i32;
    if mx < bx || mx >= bx + bw {
        return None;
    }
    // 1. 3-pill Theme Mode bar at wy+64..wy+96
    let seg_w = (bw - 12) / 3;
    if my >= (wy + 64) as i32 && my < (wy + 96) as i32 {
        for mi in 0..3i32 {
            let sx = bx + mi * (seg_w + 6);
            if mx >= sx && mx < sx + seg_w {
                return Some(mi as usize);
            }
        }
    }
    // 2. 2x2 Visual Wallpaper Preview Cards at wy+124..wy+216
    let cw = (bw - 10) / 2;
    for wi in 0..4i32 {
        let col = wi % 2;
        let row = wi / 2;
        let cx = bx + col * (cw + 10);
        let cy = (wy as i32) + 124 + row * 48;
        if mx >= cx && mx < cx + cw && my >= cy && my < cy + 42 {
            return Some(3 + wi as usize);
        }
    }
    // 3. 8 Accent Color Swatches at wy+226..wy+254
    if my >= (wy + 226) as i32 && my < (wy + 254) as i32 {
        let sw = (bw - 21) / 8;
        for i in 0..8i32 {
            let sx = bx + i * (sw + 3);
            if mx >= sx && mx < sx + sw {
                return Some(10 + i as usize);
            }
        }
    }
    // 4. Glass Blur Toggle Button at wy+262..wy+294
    if my >= (wy + 262) as i32 && my < (wy + 296) as i32 {
        return Some(7);
    }
    None
}

/// Hit-tests Window 4 (Notlar, Donanim Raporu & Paint Studio):
/// Returns: 100=NotesTab, 101=PaintTab, 102=Clear/Reset, 103=HwReportTab, 200..=207=PaintColor, 1000+idx=CanvasCell
pub fn hit_notes_paint(st: &DesktopState, fb_w: usize, fb_h: usize, mx: i32, my: i32) -> Option<usize> {
    if !st.wm.wins[4].open {
        return None;
    }
    let (wx, wy, _, _) = win_rect(st, fb_w, fb_h, 4);
    let side_w = 124i32;
    if mx >= (wx as i32 + 6) && mx < (wx as i32 + side_w - 4) {
        if my >= (wy as i32 + 58) && my < (wy as i32 + 84) {
            return Some(100);
        }
        if my >= (wy as i32 + 88) && my < (wy as i32 + 114) {
            return Some(103);
        }
        if my >= (wy as i32 + 118) && my < (wy as i32 + 144) {
            return Some(101);
        }
        if my >= (wy as i32 + 160) && my < (wy as i32 + 188) {
            return Some(102);
        }
    }
    let rx = (wx as i32) + side_w + 14;
    if st.notes_tab == 2 {
        let cy0 = (wy + 64) as i32;
        if mx >= rx && mx < rx + 320 && my >= cy0 && my < cy0 + 128 {
            let cx = ((mx - rx) / 10) as usize;
            let cy = ((my - cy0) / 8) as usize;
            if cx < 32 && cy < 16 {
                return Some(1000 + cy * 32 + cx);
            }
        }
        let sy0 = (wy + 202) as i32;
        if my >= sy0 && my < sy0 + 24 && mx >= rx && mx < rx + 8 * 38 {
            let idx = ((mx - rx) / 38) as usize;
            if idx < 8 {
                return Some(200 + idx);
            }
        }
    }
    None
}

/// Hit-tests clickable rows inside Spotlight Launcher (0..=4).
pub fn hit_spotlight_item(st: &DesktopState, fb_w: usize, mx: i32, my: i32) -> Option<usize> {
    if !st.spotlight_open {
        return None;
    }
    let sw = 420i32;
    let sx = (fb_w as i32 - sw) / 2;
    let sy = 76i32;
    if mx >= sx + 14 && mx < sx + sw - 14 {
        for i in 0..5i32 {
            let ry = sy + 44 + i * 28;
            if my >= ry && my < ry + 25 {
                return Some(i as usize);
            }
        }
    }
    None
}

/// Hit-tests the bottom-right 14x14 resize grip of an open non-maximized window.
pub fn hit_resize_grip(st: &DesktopState, fb_w: usize, fb_h: usize, wi: usize, mx: i32, my: i32) -> bool {
    if !st.wm.wins[wi].open || st.wm.wins[wi].maximized {
        return false;
    }
    let (wx, wy, ww, wh) = win_rect(st, fb_w, fb_h, wi);
    let rx = (wx + ww) as i32;
    let ry = (wy + wh) as i32;
    mx >= rx - 16 && mx <= rx && my >= ry - 16 && my <= ry
}

fn fmt_i64(v: i64, buf: &mut [u8; 24]) -> &str {
    if v == 0 {
        buf[0] = b'0';
        return core::str::from_utf8(&buf[..1]).unwrap_or("0");
    }
    let neg = v < 0;
    let mut u = if neg { v.wrapping_neg() as u64 } else { v as u64 };
    let mut pos = 24usize;
    while u > 0 && pos > 1 {
        pos -= 1;
        buf[pos] = b'0' + (u % 10) as u8;
        u /= 10;
    }
    if neg && pos > 0 {
        pos -= 1;
        buf[pos] = b'-';
    }
    core::str::from_utf8(&buf[pos..24]).unwrap_or("0")
}

fn draw_icon_aa(fb: &mut Framebuffer, x: usize, y: usize, idx: usize, color: u32) {
    let data = get_icon_aa(idx);
    for row in 0..ICON_AA_SIZE {
        let row_off = row * (ICON_AA_SIZE / 2);
        for col in 0..ICON_AA_SIZE {
            let byte = data[row_off + (col >> 1)];
            let nib = if (col & 1) == 0 { byte >> 4 } else { byte & 0x0F };
            if nib != 0 {
                fb.blend_pixel(x + col, y + row, color, nib * 17);
            }
        }
    }
}

fn draw_big_str(fb: &mut Framebuffer, x: usize, y: usize, s: &str, color: u32) {
    let mut cx = x;
    for b in s.bytes() {
        if let Some((adv, data)) = big_glyph(b) {
            for row in 0..BIG_H {
                let row_off = row * (BIG_W / 2);
                for col in 0..BIG_W {
                    let byte = data[row_off + (col >> 1)];
                    let nib = if (col & 1) == 0 { byte >> 4 } else { byte & 0x0F };
                    if nib != 0 {
                        fb.blend_pixel(cx + col, y + row, color, nib * 17);
                    }
                }
            }
            cx += adv as usize;
        } else {
            cx += 8;
        }
    }
}

fn draw_icon_16(fb: &mut Framebuffer, x: usize, y: usize, bits: &[u16; 16], color: u32, scale: usize) {
    for (ry, &row) in bits.iter().enumerate() {
        for rx in 0..16usize {
            if (row & (1u16 << (15 - rx))) != 0 {
                for sy in 0..scale {
                    for sx in 0..scale {
                        fb.put_pixel(x + rx * scale + sx, y + ry * scale + sy, color);
                    }
                }
            }
        }
    }
}

fn draw_glass_panel(
    fb: &mut Framebuffer,
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    r: usize,
    bg: u32,
    alpha: u8,
    border: u32,
    is_glass: bool,
    blur_on: bool,
) {
    // 3-layer soft ambient drop shadow (matching Liquid Glass elevation)
    fb.fill_rounded_rect(x.saturating_sub(2), y + 8, w + 6, h + 4, r + 2, 0x000000, 16);
    fb.fill_rounded_rect(x + 1, y + 6, w + 2, h + 2, r + 1, 0x000000, 24);
    fb.fill_rounded_rect(x + 2, y + 4, w, h, r, 0x000000, 32);
    if is_glass && blur_on {
        fb.blur_rect(x, y, w, h);
    }
    fb.fill_rounded_rect(x, y, w, h, r, bg, alpha);
    if is_glass {
        // Subtle specular top glass highlight + TRUE rounded border (zero square corners!)
        fb.fill_rect(x + r, y + 1, w.saturating_sub(r * 2), 1, 0xFFFFFF, 95);
        fb.draw_rounded_border(x, y, w, h, r, 0xCBD5E1, 68);
    } else {
        fb.draw_rounded_border(x, y, w, h, r, border, 110);
    }
}

fn draw_topbar(fb: &mut Framebuffer, st: &DesktopState, pal: &ThemeColors, draw_str: DrawStrFn) {
    let w = fb.width;
    let is_glass = st.mode == ThemeMode::Glass;
    let bar_x = 10usize;
    let bar_y = 6usize;
    let bar_w = w.saturating_sub(20);
    let bar_h = 30usize;

    if is_glass && st.settings.blur_enabled {
        fb.blur_rect(bar_x, bar_y, bar_w, bar_h);
    }
    fb.fill_rounded_rect(bar_x, bar_y, bar_w, bar_h, 14, pal.panel_bg, if is_glass { 172 } else { pal.panel_alpha });
    fb.draw_rounded_border(bar_x, bar_y, bar_w, bar_h, 14, 0xCBD5E1, if is_glass { 65 } else { 85 });

    // Left Pill 1: Brand ("AuroraOS")
    fb.fill_rounded_rect(18, 10, 88, 22, 11, 0x1E293B, 145);
    fb.draw_rounded_border(18, 10, 88, 22, 11, 0xCBD5E1, 45);
    draw_str(fb, 30, 13, "AuroraOS", pal.text);

    // Left Pill 2: Workspace switcher (1 | 2)
    fb.fill_rounded_rect(114, 10, 56, 22, 11, 0x1E293B, 145);
    fb.draw_rounded_border(114, 10, 56, 22, 11, 0xCBD5E1, 45);
    if st.active_ws == 0 {
        fb.fill_rounded_rect(117, 12, 24, 18, 9, 0x3B82F6, 235);
    } else {
        fb.fill_rounded_rect(143, 12, 24, 18, 9, 0x3B82F6, 235);
    }
    draw_str(fb, 126, 13, "1", if st.active_ws == 0 { 0xFFFFFF } else { pal.text_dim });
    draw_str(fb, 152, 13, "2", if st.active_ws == 1 { 0xFFFFFF } else { pal.text_dim });

    // Active window short title next to workspaces
    let active_lbl = match st.wm.top_focused() {
        Some(0) => "Terminal",
        Some(1) => "Bu Bilgisayar",
        Some(2) => "Sistem Izleyici",
        Some(3) => "Hesap Makinesi",
        Some(4) => "Notlar & Paint",
        Some(5) => "Ayarlar",
        _ => "Masaustu",
    };
    draw_str(fb, 180, 13, active_lbl, pal.text_dim);

    // Center Pill: Live Date & Clock (Waybar style)
    let rtc = read_rtc();
    let mut clk = [b'0'; 8];
    clk[0] = b'0' + (rtc.hour / 10) % 10;
    clk[1] = b'0' + rtc.hour % 10;
    clk[2] = b':';
    clk[3] = b'0' + (rtc.min / 10) % 10;
    clk[4] = b'0' + rtc.min % 10;
    clk[5] = b':';
    clk[6] = b'0' + (rtc.sec / 10) % 10;
    clk[7] = b'0' + rtc.sec % 10;
    let clk_str = core::str::from_utf8(&clk).unwrap_or("00:00:00");
    let cp_w = 104usize;
    let cp_x = w / 2 - cp_w / 2;
    fb.fill_rounded_rect(cp_x, 10, cp_w, 22, 11, 0x1E293B, 155);
    fb.draw_rounded_border(cp_x, 10, cp_w, 22, 11, 0xCBD5E1, 55);
    let tw = measure_aa_str(clk_str);
    draw_str(fb, w / 2 - tw / 2, 13, clk_str, pal.text);

    // Right Pill 1: REAL Live CPU & UEFI RAM Telemetry chip (zero fake numbers!)
    let tel_w = 166usize;
    let tel_x = w.saturating_sub(330);
    fb.fill_rounded_rect(tel_x, 10, tel_w, 22, 11, 0x1E293B, 150);
    fb.draw_rounded_border(tel_x, 10, tel_w, 22, 11, 0xCBD5E1, 45);
    fb.fill_rounded_rect(tel_x + 9, 18, 6, 6, 3, 0x34D399, 255);
    let mut tbuf = [0u8; 32];
    let mut tp = 0usize;
    for &b in b"CPU " { tbuf[tp] = b; tp += 1; }
    let mut nb1 = [0u8; 24];
    for &b in fmt_i64(st.cpu_load_pct as i64, &mut nb1).as_bytes() { if tp < 31 { tbuf[tp] = b; tp += 1; } }
    for &b in b"% | RAM " { if tp < 31 { tbuf[tp] = b; tp += 1; } }
    let mut nb2 = [0u8; 24];
    for &b in fmt_i64(st.mem.used_pct() as i64, &mut nb2).as_bytes() { if tp < 31 { tbuf[tp] = b; tp += 1; } }
    if tp < 31 { tbuf[tp] = b'%'; tp += 1; }
    let tel_s = core::str::from_utf8(&tbuf[..tp]).unwrap_or("CPU | RAM");
    draw_str(fb, tel_x + 20, 13, tel_s, pal.text);

    // Right Pill 2: Theme Mode button
    let mode_lbl = match st.mode {
        ThemeMode::Dark => "Dark",
        ThemeMode::Light => "Light",
        ThemeMode::Glass => "Glass",
    };
    let tx = w.saturating_sub(156);
    fb.fill_rounded_rect(tx, 10, 68, 22, 11, pal.accent, 60);
    fb.draw_rounded_border(tx, 10, 68, 22, 11, pal.accent, 135);
    let mw = measure_aa_str(mode_lbl);
    draw_str(fb, tx + (68usize.saturating_sub(mw)) / 2, 13, mode_lbl, pal.text);

    // Right Pill 3: Shell / Exit button
    let ex = w.saturating_sub(82);
    fb.fill_rounded_rect(ex, 10, 64, 22, 11, 0xEF4444, 65);
    fb.draw_rounded_border(ex, 10, 64, 22, 11, 0xEF4444, 140);
    let sw = measure_aa_str("Shell");
    draw_str(fb, ex + (64usize.saturating_sub(sw)) / 2, 13, "Shell", pal.text);
}

fn draw_shortcuts(fb: &mut Framebuffer, st: &DesktopState, pal: &ThemeColors, draw_str: DrawStrFn) {
    let icon_colors: [u32; 4] = [0x38BDF8, 0x60A5FA, 0x34D399, 0xFACC15];
    let icon_ids: [usize; 4] = [1, 0, 8, 4];
    for i in 0..SHORTCUT_COUNT {
        let (x, y, w, h) = shortcut_rect(i);
        let (ux, uy, uw, _) = (x as usize, y as usize, w as usize, h as usize);
        let hov = (st.mouse.x as i32) >= x && (st.mouse.x as i32) < x + w
            && (st.mouse.y as i32) >= y && (st.mouse.y as i32) < y + h;
        // 52x52 rounded-square glass tile with crisp 24x24 AA icon (exact my-modern-os proportions!)
        let tx = ux + (uw.saturating_sub(52)) / 2;
        let ty = uy + 2;
        fb.fill_rounded_rect(tx, ty + 3, 52, 52, 14, 0x000000, 38);
        fb.fill_rounded_rect(tx, ty, 52, 52, 14, if hov { pal.accent } else { 0x0E1528 }, if hov { 115 } else { 185 });
        fb.draw_rounded_border(tx, ty, 52, 52, 14, if hov { pal.accent } else { 0xCBD5E1 }, if hov { 190 } else { 68 });
        draw_icon_aa(fb, tx + 14, ty + 14, icon_ids[i % 4], icon_colors[i % 4]);
        // Clean borderless centered label with soft drop shadow underneath!
        let lbl = shortcut_label(i);
        let lw = measure_aa_str(lbl);
        let lx = ux + uw.saturating_sub(lw) / 2;
        draw_str(fb, lx + 1, uy + 58, lbl, 0x050814);
        draw_str(fb, lx, uy + 57, lbl, pal.text);
    }
}

fn draw_windows(
    fb: &mut Framebuffer,
    st: &DesktopState,
    pal: &ThemeColors,
    vendor: &str,
    draw_str: DrawStrFn,
) {
    let is_glass = st.mode == ThemeMode::Glass;
    let blur_on = st.settings.blur_enabled;
    let titles = [
        "Aurora Terminal",
        "Bu Bilgisayar",
        "Sistem Izleyici",
        "Hesap Makinesi",
        "Notlar & Paint Studio",
        "Kisisellestir & Ayarlar",
    ];
    // Render strictly in Z-order (bottom -> top)!
    for zi in 0..WIN_COUNT {
        let i = st.wm.z_order[zi];
        if !st.wm.wins[i].open {
            continue;
        }
        let (wx, wy, ww, wh) = win_rect(st, fb.width, fb.height, i);
        let focused = st.wm.wins[i].focused;
        let bdr = if focused { pal.accent } else { pal.border };
        draw_glass_panel(fb, wx, wy, ww, wh, 14, pal.win_bg, pal.win_alpha, bdr, is_glass, blur_on);
        // Subtle frosted titlebar tint strip
        fb.fill_rounded_rect(wx + 1, wy + 1, ww.saturating_sub(2), 28, 13, pal.panel_bg, if is_glass { 105 } else { 155 });
        fb.fill_rect(wx + 1, wy + 29, ww.saturating_sub(2), 1, 0xCBD5E1, if focused { 55 } else { 35 });
        // macOS Traffic lights with specular highlight
        fb.fill_rounded_rect(wx + 12, wy + 10, 10, 10, 5, 0xFF5F56, 255);
        fb.put_pixel(wx + 15, wy + 12, 0xFFB3AE);
        fb.fill_rounded_rect(wx + 28, wy + 10, 10, 10, 5, 0xFFBD2E, 255);
        fb.put_pixel(wx + 31, wy + 12, 0xFFE39E);
        fb.fill_rounded_rect(wx + 44, wy + 10, 10, 10, 5, 0x27C93F, 255);
        fb.put_pixel(wx + 47, wy + 12, 0x9EF0AA);
        // Centered window title (my-modern-os style!)
        let t_w = measure_aa_str(titles[i]);
        let tx = wx + ww.saturating_sub(t_w) / 2;
        draw_str(fb, tx, wy + 8, titles[i], if focused { pal.text } else { pal.text_dim });
        // Right subtle grid/snap button
        fb.fill_rounded_rect(wx + ww - 28, wy + 6, 18, 18, 5, 0x1E293B, 140);
        fb.draw_rounded_border(wx + ww - 28, wy + 6, 18, 18, 5, 0xCBD5E1, 45);
        fb.fill_rect(wx + ww - 23, wy + 11, 3, 3, pal.text_dim, 200);
        fb.fill_rect(wx + ww - 18, wy + 11, 3, 3, pal.text_dim, 200);
        fb.fill_rect(wx + ww - 23, wy + 16, 3, 3, pal.text_dim, 200);
        fb.fill_rect(wx + ww - 18, wy + 16, 3, 3, pal.text_dim, 200);
        // Subtle bottom-right resize grip indicator
        if !st.wm.wins[i].maximized {
            fb.fill_rect(wx + ww - 11, wy + wh - 4, 6, 2, pal.border, 120);
            fb.fill_rect(wx + ww - 4, wy + wh - 11, 2, 6, pal.border, 120);
        }

        let bx = wx + 16;
        let by = wy + 40;
        match i {
            0 => {
                // Live Interactive Desktop Terminal!
                for row in 0..6usize {
                    let s = st.term.hist_str(row);
                    if !s.is_empty() {
                        let col = if row == 5 { pal.accent } else { pal.text };
                        draw_str(fb, bx, by + row * 22, s, col);
                    }
                }
                if let Some(code) = st.last_exit {
                    let mut hex = [b'0'; 10];
                    hex[0] = b'0';
                    hex[1] = b'x';
                    let digits = b"0123456789ABCDEF";
                    for k in 0..8 {
                        hex[2 + k] = digits[((code >> ((7 - k) * 4)) & 0xF) as usize];
                    }
                    let hs = core::str::from_utf8(&hex).unwrap_or("0x0");
                    draw_str(fb, bx, wy + wh - 66, "Last Win32/64 Exit: ", pal.text_dim);
                    draw_str(fb, bx + 20 * 8, wy + wh - 66, hs, 0x34D399);
                }
                let py = wy + wh - 40;
                fb.fill_rounded_rect(bx, py, ww.saturating_sub(32), 28, 8, pal.panel_bg, 210);
                fb.draw_rounded_border(bx, py, ww.saturating_sub(32), 28, 8, if focused { pal.accent } else { pal.border }, 130);
                draw_str(fb, bx + 10, py + 6, "aurora>", pal.accent);
                let in_s = st.term.input_str();
                draw_str(fb, bx + 64, py + 6, in_s, pal.text);
                if focused {
                    let cx = bx + 64 + measure_aa_str(in_s) + 2;
                    fb.fill_rect(cx, py + 7, 2, 14, pal.accent, 235);
                }
            }
            1 => {
                // Window 1: "Bu Bilgisayar" — 100% REAL UEFI BlockIO Disks, Live FAT32 Directory Browser & Hardware!
                let side_w = 126usize;
                fb.fill_rect(wx + 1, wy + 30, side_w, wh.saturating_sub(31), 0x090F22, 120);
                fb.fill_rect(wx + side_w + 1, wy + 30, 1, wh.saturating_sub(31), 0xCBD5E1, 40);

                // Clickable Left Sidebar (every item works!)
                draw_str(fb, wx + 12, wy + 40, "GEZGIN", pal.text_dim);
                let side_items: [(&str, usize); 6] = [
                    ("Bu Bilgisayar", 58),
                    ("Kok Dizin (\\)", 86),
                    ("Uygulamalar", 114),
                    ("EFI Yukleyici", 142),
                    ("PCI Donanim", 194),
                    ("Sistem Izleyici", 222),
                ];
                draw_str(fb, wx + 12, wy + 174, "DONANIM", pal.text_dim);
                for (si, &(slbl, sy_off)) in side_items.iter().enumerate() {
                    let sy = wy + sy_off;
                    let active = st.exp_sidebar == si;
                    let hov = (st.mouse.x as i32) >= (wx + 6) as i32
                        && (st.mouse.x as i32) < (wx + side_w - 4) as i32
                        && (st.mouse.y as i32) >= sy as i32
                        && (st.mouse.y as i32) < (sy + 24) as i32;
                    if active || hov {
                        fb.fill_rounded_rect(wx + 6, sy, side_w - 12, 24, 7, if active { 0x2563EB } else { 0x1E293B }, if active { 210 } else { 155 });
                    }
                    draw_str(fb, wx + 14, sy + 4, slbl, if active { 0xFFFFFF } else { pal.text_dim });
                }

                // Right Main Content Area
                let rx = wx + side_w + 14;
                let rw = ww.saturating_sub(side_w + 28);

                match st.exp_view {
                    0 => {
                        // VIEW 0: REAL UEFI Physical Disks & Mounted Volumes
                        draw_str(fb, rx, wy + 38, "Bagli Gercek Diskler ve Bolumler (Tikla Ac):", pal.text);
                        if st.disk_count == 0 {
                            draw_str(fb, rx, wy + 72, "UEFI BlockIO uzerinde disk bulunamadi.", pal.text_dim);
                        }
                        for di in 0..st.disk_count.min(4) {
                            let d = &st.disks[di];
                            let dy = wy + 64 + di * 60;
                            let hov = (st.mouse.x as i32) >= rx as i32
                                && (st.mouse.x as i32) < (rx + rw) as i32
                                && (st.mouse.y as i32) >= dy as i32
                                && (st.mouse.y as i32) < (dy + 52) as i32;
                            fb.fill_rounded_rect(rx, dy, rw, 52, 10, if hov { 0x172554 } else { 0x0E152B }, 195);
                            fb.draw_rounded_border(rx, dy, rw, 52, 10, if hov { pal.accent } else { 0xCBD5E1 }, if hov { 185 } else { 55 });
                            draw_icon_aa(fb, rx + 10, dy + 14, if d.has_fs { 1 } else { 6 }, if d.is_boot { 0x38BDF8 } else { 0xA855F7 });

                            // Title: e.g. "Disk 0 (C:) — AURORA_BOOT [FAT32]" or "Disk 1 — FIZIKSEL_DISK [HAM]"
                            let mut hbuf = [0u8; 48];
                            let mut hp = 0usize;
                            let tag = if d.is_boot {
                                b"UEFI Boot (C:) - " as &[u8]
                            } else if d.has_fs {
                                b"FAT32 Bolum - " as &[u8]
                            } else {
                                b"Fiziksel Disk - " as &[u8]
                            };
                            for &b in tag { if hp < 47 { hbuf[hp] = b; hp += 1; } }
                            for &b in d.label_str().as_bytes() { if hp < 47 { hbuf[hp] = b; hp += 1; } }
                            let hs = core::str::from_utf8(&hbuf[..hp]).unwrap_or("Disk");
                            draw_str(fb, rx + 42, dy + 6, hs, pal.text);

                            // Progress bar (exact real used % for FAT32, or full slate bar for unformatted raw disk)
                            let bar_w = rw.saturating_sub(56);
                            fb.fill_rounded_rect(rx + 42, dy + 25, bar_w, 6, 3, 0x1E293B, 225);
                            if d.has_fs {
                                let upct = d.used_pct().max(4);
                                fb.fill_rounded_rect(rx + 42, dy + 25, (bar_w * upct) / 100, 6, 3, 0x38BDF8, 245);
                            } else {
                                fb.fill_rounded_rect(rx + 42, dy + 25, bar_w, 6, 3, 0x64748B, 140);
                            }

                            // Exact real byte size & free space (ZERO fake numbers!)
                            let mut b1 = [0u8; 28];
                            let tot_s = fmt_bytes(d.total_bytes, &mut b1);
                            let mut sline = [0u8; 56];
                            let mut sp = 0usize;
                            if d.has_fs {
                                let mut b2 = [0u8; 28];
                                let free_s = fmt_bytes(d.free_bytes, &mut b2);
                                for &b in free_s.as_bytes() { if sp < 55 { sline[sp] = b; sp += 1; } }
                                for &b in b" bos / " { if sp < 55 { sline[sp] = b; sp += 1; } }
                                for &b in tot_s.as_bytes() { if sp < 55 { sline[sp] = b; sp += 1; } }
                                for &b in b" (FAT32 - Tikla Ac)" { if sp < 55 { sline[sp] = b; sp += 1; } }
                            } else {
                                for &b in tot_s.as_bytes() { if sp < 55 { sline[sp] = b; sp += 1; } }
                                for &b in b" Toplam (Ham VDI/ATA - Tikla Incele)" { if sp < 55 { sline[sp] = b; sp += 1; } }
                            }
                            let ss = core::str::from_utf8(&sline[..sp]).unwrap_or("");
                            draw_str(fb, rx + 42, dy + 34, ss, pal.text_dim);
                        }
                    }
                    1 => {
                        // VIEW 1: LIVE UEFI DIRECTORY BROWSER (real folders & files from disk!)
                        fb.fill_rounded_rect(rx, wy + 36, 78, 24, 7, 0x1E293B, 200);
                        fb.draw_rounded_border(rx, wy + 36, 78, 24, 7, pal.accent, 130);
                        draw_str(fb, rx + 10, wy + 40, "<- Geri", pal.text);

                        draw_str(fb, rx + 88, wy + 40, "Konum:", pal.text_dim);
                        draw_str(fb, rx + 140, wy + 40, st.exp_path_str(), 0x38BDF8);

                        if st.exp_entry_count == 0 {
                            draw_str(fb, rx, wy + 80, "Bu klasor bos.", pal.text_dim);
                        } else {
                            let col_w = (rw.saturating_sub(8)) / 2;
                            for ei in 0..st.exp_entry_count.min(12) {
                                let ent = &st.exp_entries[ei];
                                if !ent.valid {
                                    continue;
                                }
                                let r = ei / 2;
                                let c = ei % 2;
                                let ex = rx + c * (col_w + 8);
                                let ey = wy + 68 + r * 36;
                                let hov = (st.mouse.x as i32) >= ex as i32
                                    && (st.mouse.x as i32) < (ex + col_w) as i32
                                    && (st.mouse.y as i32) >= ey as i32
                                    && (st.mouse.y as i32) < (ey + 32) as i32;
                                fb.fill_rounded_rect(ex, ey, col_w, 32, 8, if hov { 0x1D4ED8 } else { 0x0E152B }, if hov { 180 } else { 185 });
                                fb.draw_rounded_border(ex, ey, col_w, 32, 8, if hov { 0x60A5FA } else { 0xCBD5E1 }, if hov { 190 } else { 45 });
                                if ent.is_dir {
                                    draw_icon_aa(fb, ex + 6, ey + 4, 6, 0x38BDF8);
                                    draw_str(fb, ex + 34, ey + 8, ent.name_str(), 0xFFFFFF);
                                    let dw = measure_aa_str("<DIR>");
                                    draw_str(fb, ex + col_w.saturating_sub(dw + 8), ey + 8, "<DIR>", 0x38BDF8);
                                } else {
                                    draw_icon_aa(fb, ex + 6, ey + 4, 4, 0xFACC15);
                                    draw_str(fb, ex + 34, ey + 8, ent.name_str(), pal.text);
                                    let mut sbuf = [0u8; 28];
                                    let sz_s = fmt_bytes(ent.size_bytes, &mut sbuf);
                                    let sw = measure_aa_str(sz_s);
                                    draw_str(fb, ex + col_w.saturating_sub(sw + 8), ey + 8, sz_s, pal.text_dim);
                                }
                            }
                        }
                    }
                    2 => {
                        // VIEW 2: RAW PHYSICAL DISK LBA-0 / MBR / GPT INSPECTOR (e.g. user's 3 GB VirtualBox VDI!)
                        fb.fill_rounded_rect(rx, wy + 36, 106, 24, 7, 0x1E293B, 200);
                        fb.draw_rounded_border(rx, wy + 36, 106, 24, 7, pal.accent, 130);
                        draw_str(fb, rx + 10, wy + 40, "<- Suruculer", pal.text);
                        draw_str(fb, rx + 118, wy + 40, "Fiziksel Disk LBA-0 Analizi", 0xA855F7);

                        let d = &st.disks[st.exp_disk_idx.min(5)];
                        fb.fill_rounded_rect(rx, wy + 68, rw, 176, 10, 0x0A1022, 210);
                        fb.draw_rounded_border(rx, wy + 68, rw, 176, 10, 0xCBD5E1, 55);
                        draw_str(fb, rx + 14, wy + 80, st.raw_disk_desc, 0x38BDF8);

                        let mut b1 = [0u8; 28];
                        let ts = fmt_bytes(d.total_bytes, &mut b1);
                        draw_str(fb, rx + 14, wy + 106, "Gercek Kapasite :", pal.text_dim);
                        draw_str(fb, rx + 146, wy + 106, ts, 0xFFFFFF);

                        let mut nbuf = [0u8; 24];
                        let secs = if d.block_size > 0 { d.total_bytes / (d.block_size as u64) } else { 0 };
                        let sec_s = fmt_i64(secs as i64, &mut nbuf);
                        draw_str(fb, rx + 14, wy + 130, "Toplam Sektor   :", pal.text_dim);
                        draw_str(fb, rx + 146, wy + 130, sec_s, 0x34D399);

                        let mut bbuf = [0u8; 24];
                        let bs_s = fmt_i64(d.block_size as i64, &mut bbuf);
                        draw_str(fb, rx + 14, wy + 154, "Fiziksel Blok   :", pal.text_dim);
                        draw_str(fb, rx + 146, wy + 154, bs_s, pal.text);
                        draw_str(fb, rx + 186, wy + 154, "Byte", pal.text_dim);

                        draw_str(fb, rx + 14, wy + 178, "MBR LBA0 Imzasi :", pal.text_dim);
                        draw_str(
                            fb,
                            rx + 146,
                            wy + 178,
                            if st.raw_disk_sig == 0xAA55 { "0xAA55 (Gecerli MBR/GPT)" } else { "0x0000 (Formatlanmamis Ham Disk)" },
                            if st.raw_disk_sig == 0xAA55 { 0x34D399 } else { 0xFACC15 },
                        );
                        draw_str(fb, rx + 14, wy + 206, "Not: Bu disk uzerinde bagli FAT32 bolumu yok.", pal.text_dim);
                    }
                    3 => {
                        // VIEW 3: LIVE PE32 / PE32+ / EFI BINARY INSPECTOR
                        fb.fill_rounded_rect(rx, wy + 36, 106, 24, 7, 0x1E293B, 200);
                        fb.draw_rounded_border(rx, wy + 36, 106, 24, 7, pal.accent, 130);
                        draw_str(fb, rx + 10, wy + 40, "<- Klasore Don", pal.text);

                        let fname = core::str::from_utf8(&st.insp_name[..st.insp_name_len]).unwrap_or("DOSYA");
                        draw_str(fb, rx + 118, wy + 40, fname, 0xFACC15);

                        fb.fill_rounded_rect(rx, wy + 68, rw, 170, 10, 0x0A1022, 210);
                        fb.draw_rounded_border(rx, wy + 68, rw, 170, 10, 0xCBD5E1, 55);
                        draw_str(fb, rx + 14, wy + 80, "Gercek Dosya & PE Baslik Analizi (Diskten Okundu)", 0x38BDF8);

                        let mut sb = [0u8; 28];
                        let szs = fmt_bytes(st.insp_size, &mut sb);
                        draw_str(fb, rx + 14, wy + 108, "Dosya Boyutu   :", pal.text_dim);
                        draw_str(fb, rx + 146, wy + 108, szs, 0xFFFFFF);

                        draw_str(fb, rx + 14, wy + 132, "Mimari / Format:", pal.text_dim);
                        draw_str(fb, rx + 146, wy + 132, st.insp_arch, 0x34D399);

                        let mut sec_b = [0u8; 24];
                        let sec_s = fmt_i64(st.insp_sections as i64, &mut sec_b);
                        draw_str(fb, rx + 14, wy + 156, "PE Section Sayi:", pal.text_dim);
                        draw_str(fb, rx + 146, wy + 156, sec_s, pal.text);

                        let mut hex = [b'0'; 10];
                        hex[0] = b'0'; hex[1] = b'x';
                        let digs = b"0123456789ABCDEF";
                        for k in 0..8 {
                            hex[2 + k] = digs[((st.insp_entry_rva >> ((7 - k) * 4)) & 0xF) as usize];
                        }
                        let hs = core::str::from_utf8(&hex).unwrap_or("0x0");
                        draw_str(fb, rx + 14, wy + 180, "EntryPoint RVA :", pal.text_dim);
                        draw_str(fb, rx + 146, wy + 180, hs, 0xA855F7);
                    }
                    _ => {
                        // VIEW 4: REAL LIVE PCI BUS 0 HARDWARE DISCOVERY TABLE
                        draw_str(fb, rx, wy + 38, "Canli PCIe Bus 0 Donanim ve Surucu Eslesmesi:", 0x38BDF8);
                        let mut rmods = [RecognizedModule::empty(); 16];
                        let cnt = discover_live_modules(&mut rmods);
                        for mi in 0..cnt.min(7) {
                            let m = &rmods[mi];
                            let ry = wy + 64 + mi * 30;
                            fb.fill_rounded_rect(rx, ry, rw, 26, 7, 0x0E152B, 185);
                            fb.draw_rounded_border(rx, ry, rw, 26, 7, 0xCBD5E1, 40);
                            let mut idb = [b'0'; 9];
                            let digs = b"0123456789ABCDEF";
                            for k in 0..4 {
                                idb[k] = digs[((m.vendor_id >> ((3 - k) * 4)) & 0xF) as usize];
                                idb[5 + k] = digs[((m.device_id >> ((3 - k) * 4)) & 0xF) as usize];
                            }
                            idb[4] = b':';
                            let ids = core::str::from_utf8(&idb).unwrap_or("0000:0000");
                            draw_str(fb, rx + 8, ry + 5, ids, 0xFACC15);
                            draw_str(fb, rx + 86, ry + 5, m.hw_name, pal.text);
                        }
                    }
                }

                // Bottom live status bar inside Explorer
                draw_str(fb, rx, wy + wh - 24, st.exp_status, pal.text_dim);
            }
            2 => {
                // Window 2: "Sistem Izleyici" — 100% REAL CPUID + UEFI GetMemoryMap + RDTSC Load!
                let t0_active = st.sysmon_tab == 0;
                fb.fill_rounded_rect(bx, wy + 36, 134, 24, 8, if t0_active { 0x2563EB } else { 0x1E293B }, 215);
                draw_str(fb, bx + 14, wy + 40, "Canli Performans", 0xFFFFFF);
                fb.fill_rounded_rect(bx + 144, wy + 36, 162, 24, 8, if !t0_active { 0x2563EB } else { 0x1E293B }, 215);
                draw_str(fb, bx + 156, wy + 40, "UEFI Bellek & Donanim", 0xFFFFFF);

                if st.sysmon_tab == 0 {
                    let cy_top = wy + 68;
                    let card_w = (ww.saturating_sub(42)) / 2;

                    // Stat Card 1: REAL CPU LOAD + REAL CPU BRAND + REAL CORES
                    fb.fill_rounded_rect(bx, cy_top, card_w, 68, 12, 0x0E152B, 185);
                    fb.draw_rounded_border(bx, cy_top, card_w, 68, 12, 0xCBD5E1, 50);
                    let mut clbl = [0u8; 36];
                    let mut cp = 0usize;
                    for &b in b"CPU (" { clbl[cp] = b; cp += 1; }
                    let mut cb0 = [0u8; 24];
                    for &b in fmt_i64(st.cpu_cores as i64, &mut cb0).as_bytes() { if cp < 35 { clbl[cp] = b; cp += 1; } }
                    for &b in b" Cekirdek)" { if cp < 35 { clbl[cp] = b; cp += 1; } }
                    draw_str(fb, bx + 12, cy_top + 6, core::str::from_utf8(&clbl[..cp]).unwrap_or("CPU"), pal.text_dim);

                    let mut cbuf = [0u8; 24];
                    let cs = fmt_i64(st.cpu_load_pct as i64, &mut cbuf);
                    draw_big_str(fb, bx + 12, cy_top + 20, cs, 0xF8FAFC);
                    draw_big_str(fb, bx + 12 + measure_big_str(cs), cy_top + 20, "%", 0x38BDF8);
                    // Truncate brand cleanly to fit card
                    let brand = st.cpu_brand_str();
                    let b_slice = if brand.len() > 24 { &brand[..24] } else { brand };
                    draw_str(fb, bx + 12, cy_top + 49, b_slice, pal.text_dim);

                    // Stat Card 2: REAL UEFI PHYSICAL MEMORY (Used / Total)
                    let c2x = bx + card_w + 10;
                    fb.fill_rounded_rect(c2x, cy_top, card_w, 68, 12, 0x0E152B, 185);
                    fb.draw_rounded_border(c2x, cy_top, card_w, 68, 12, 0xCBD5E1, 50);
                    draw_str(fb, c2x + 12, cy_top + 6, "FIZIKSEL RAM (UEFI)", pal.text_dim);
                    let mut rpct_b = [0u8; 24];
                    let rpct_s = fmt_i64(st.mem.used_pct() as i64, &mut rpct_b);
                    draw_big_str(fb, c2x + 12, cy_top + 20, rpct_s, 0xF8FAFC);
                    draw_big_str(fb, c2x + 12 + measure_big_str(rpct_s), cy_top + 20, "%", 0xA855F7);

                    let mut ub = [0u8; 28];
                    let mut tb = [0u8; 28];
                    let us = fmt_bytes(st.mem.used_kb * 1024, &mut ub);
                    let ts = fmt_bytes(st.mem.total_kb * 1024, &mut tb);
                    let mut rline = [0u8; 40];
                    let mut rp = 0usize;
                    for &b in us.as_bytes() { if rp < 39 { rline[rp] = b; rp += 1; } }
                    for &b in b" / " { if rp < 39 { rline[rp] = b; rp += 1; } }
                    for &b in ts.as_bytes() { if rp < 39 { rline[rp] = b; rp += 1; } }
                    draw_str(fb, c2x + 12, cy_top + 49, core::str::from_utf8(&rline[..rp]).unwrap_or(""), pal.text_dim);

                    // Real 20-Sample Telemetry Waveform Card
                    let gx = bx;
                    let gy = cy_top + 76;
                    let gw = ww.saturating_sub(32);
                    let gh = wh.saturating_sub(174).max(108);
                    fb.fill_rounded_rect(gx, gy, gw, gh, 12, 0x0A1022, 205);
                    fb.draw_rounded_border(gx, gy, gw, gh, 12, 0xCBD5E1, 45);

                    for g in 0..4usize {
                        let ly = gy + 12 + g * ((gh - 26) / 3);
                        fb.fill_rect(gx + 34, ly, gw.saturating_sub(46), 1, 0xCBD5E1, 22);
                    }
                    draw_str(fb, gx + 6, gy + 6, "100%", pal.text_dim);
                    draw_str(fb, gx + 10, gy + gh / 2 - 8, "50%", pal.text_dim);
                    draw_str(fb, gx + 14, gy + gh - 22, "0%", pal.text_dim);

                    let plot_x0 = (gx + 38) as i32;
                    let plot_w = gw.saturating_sub(52).max(40) as i32;
                    let plot_y0 = (gy + 12) as i32;
                    let plot_h = gh.saturating_sub(26).max(40) as i32;
                    let plot_bot = plot_y0 + plot_h;

                    let mut prev_cx = plot_x0;
                    let mut prev_cy = plot_y0 + (plot_h * (100 - st.cpu_hist[0] as i32)) / 100;
                    let mut prev_rx = plot_x0;
                    let mut prev_ry = plot_y0 + (plot_h * (100 - st.ram_hist[0] as i32)) / 100;

                    for s in 1..20usize {
                        let px = plot_x0 + (plot_w * (s as i32)) / 19;
                        let cpu_y = plot_y0 + (plot_h * (100 - st.cpu_hist[s] as i32)) / 100;
                        let ram_y = plot_y0 + (plot_h * (100 - st.ram_hist[s] as i32)) / 100;
                        let seg_w = (px - prev_cx).max(1) as usize;
                        let mid_ry = ((prev_ry + ram_y) / 2) as usize;
                        let mid_cy = ((prev_cy + cpu_y) / 2) as usize;
                        if (plot_bot as usize) > mid_ry {
                            fb.fill_rect(prev_rx as usize, mid_ry, seg_w, (plot_bot as usize) - mid_ry, 0xA855F7, 16);
                        }
                        if (plot_bot as usize) > mid_cy {
                            fb.fill_rect(prev_cx as usize, mid_cy, seg_w, (plot_bot as usize) - mid_cy, 0x38BDF8, 22);
                        }
                        fb.draw_line(prev_rx, prev_ry - 1, px, ram_y - 1, 0xA855F7, 85);
                        fb.draw_line(prev_rx, prev_ry + 1, px, ram_y + 1, 0xA855F7, 85);
                        fb.draw_line(prev_rx, prev_ry, px, ram_y, 0xC084FC, 250);

                        fb.draw_line(prev_cx, prev_cy - 1, px, cpu_y - 1, 0x38BDF8, 85);
                        fb.draw_line(prev_cx, prev_cy + 1, px, cpu_y + 1, 0x38BDF8, 85);
                        fb.draw_line(prev_cx, prev_cy, px, cpu_y, 0x38BDF8, 255);

                        prev_cx = px; prev_cy = cpu_y;
                        prev_rx = px; prev_ry = ram_y;
                    }
                    fb.fill_rounded_rect((prev_rx - 4) as usize, (prev_ry - 4) as usize, 8, 8, 4, 0xA855F7, 140);
                    fb.fill_rounded_rect((prev_rx - 2) as usize, (prev_ry - 2) as usize, 4, 4, 2, 0xFFFFFF, 255);
                    fb.fill_rounded_rect((prev_cx - 4) as usize, (prev_cy - 4) as usize, 8, 8, 4, 0x38BDF8, 140);
                    fb.fill_rounded_rect((prev_cx - 2) as usize, (prev_cy - 2) as usize, 4, 4, 2, 0xFFFFFF, 255);

                    let fy = gy + gh + 5;
                    fb.fill_rounded_rect(gx + 2, fy + 5, 6, 6, 3, 0x38BDF8, 255);
                    draw_str(fb, gx + 12, fy, "Gercek CPU %", 0x38BDF8);
                    fb.fill_rounded_rect(gx + 104, fy + 5, 6, 6, 3, 0xA855F7, 255);
                    draw_str(fb, gx + 114, fy, "UEFI RAM %", 0xA855F7);
                    let _ = vendor;
                } else {
                    // Tab 1: Detailed Real UEFI MemoryMap, Motherboard, Disk Count & E1000 NIC
                    let cy0 = wy + 70;
                    fb.fill_rounded_rect(bx, cy0, ww.saturating_sub(32), wh.saturating_sub(86), 10, 0x0A1022, 205);
                    fb.draw_rounded_border(bx, cy0, ww.saturating_sub(32), wh.saturating_sub(86), 10, 0xCBD5E1, 50);

                    draw_str(fb, bx + 14, cy0 + 10, "Islemci (CPUID) :", pal.text_dim);
                    draw_str(fb, bx + 142, cy0 + 10, st.cpu_brand_str(), 0xFFFFFF);

                    draw_str(fb, bx + 14, cy0 + 34, "Anakart / Yonga :", pal.text_dim);
                    draw_str(fb, bx + 142, cy0 + 34, st.mobo_name, 0x38BDF8);

                    let mut b_tot = [0u8; 28];
                    let mut b_free = [0u8; 28];
                    let mut b_used = [0u8; 28];
                    draw_str(fb, bx + 14, cy0 + 58, "Toplam RAM      :", pal.text_dim);
                    draw_str(fb, bx + 142, cy0 + 58, fmt_bytes(st.mem.total_kb * 1024, &mut b_tot), 0x34D399);

                    draw_str(fb, bx + 14, cy0 + 82, "Kullanilan / Bos:", pal.text_dim);
                    draw_str(fb, bx + 142, cy0 + 82, fmt_bytes(st.mem.used_kb * 1024, &mut b_used), 0xA855F7);
                    draw_str(fb, bx + 230, cy0 + 82, fmt_bytes(st.mem.free_kb * 1024, &mut b_free), 0x34D399);

                    let mut rg_b = [0u8; 24];
                    draw_str(fb, bx + 14, cy0 + 106, "UEFI Mem Bolgesi:", pal.text_dim);
                    draw_str(fb, bx + 142, cy0 + 106, fmt_i64(st.mem.regions as i64, &mut rg_b), pal.text);

                    let mut dk_b = [0u8; 24];
                    draw_str(fb, bx + 14, cy0 + 130, "PCI / Disk Sayi :", pal.text_dim);
                    draw_str(fb, bx + 142, cy0 + 130, fmt_i64(st.pci_count as i64, &mut dk_b), 0xFACC15);
                    let mut dk_b2 = [0u8; 24];
                    draw_str(fb, bx + 180, cy0 + 130, "PCI  |  Disk:", pal.text_dim);
                    draw_str(fb, bx + 272, cy0 + 130, fmt_i64(st.disk_count as i64, &mut dk_b2), 0x38BDF8);

                    draw_str(fb, bx + 14, cy0 + 154, "Ethernet (NIC)  :", pal.text_dim);
                    if st.nic.found {
                        let mut mb = [b'0'; 17];
                        let ms = format_mac(&st.nic.mac, &mut mb);
                        draw_str(fb, bx + 142, cy0 + 154, ms, 0x34D399);
                    } else {
                        draw_str(fb, bx + 142, cy0 + 154, "Loopback 127.0.0.1", pal.text_dim);
                    }
                }
            }
            3 => {
                // Hesap Makinesi — 5x4 full functional keypad (C, +/-, %, /, 7..9*, 4..6-, 1..3+, 0, <, 00, =)!
                fb.fill_rounded_rect(bx, by, ww.saturating_sub(32), 54, 12, 0x0A1022, 215);
                fb.draw_rounded_border(bx, by, ww.saturating_sub(32), 54, 12, 0xCBD5E1, 45);
                let disp_val = if st.calc.cur != 0 || st.calc.op == CalcOp::None {
                    st.calc.cur
                } else {
                    st.calc.acc
                };
                let mut cbuf = [0u8; 24];
                let cs = fmt_i64(disp_val, &mut cbuf);
                let op_ch = match st.calc.op {
                    CalcOp::Add => "+",
                    CalcOp::Sub => "-",
                    CalcOp::Mul => "*",
                    CalcOp::Div => "/",
                    CalcOp::None => "",
                };
                if !op_ch.is_empty() {
                    draw_str(fb, bx + 14, by + 18, op_ch, 0x38BDF8);
                }
                let dw = measure_big_str(cs);
                let dx_num = (bx + ww.saturating_sub(46)).saturating_sub(dw);
                draw_big_str(fb, dx_num, by + 13, cs, 0xF8FAFC);

                let grid_w = ww.saturating_sub(32);
                let bw = (grid_w.saturating_sub(18)) / 4;
                let bh = 38usize;
                for r in 0..5usize {
                    for c in 0..4usize {
                        let x0 = bx + c * (bw + 6);
                        let y0 = wy + 104 + r * (bh + 6);
                        let hov = (st.mouse.x as i32) >= x0 as i32
                            && (st.mouse.x as i32) < (x0 + bw) as i32
                            && (st.mouse.y as i32) >= y0 as i32
                            && (st.mouse.y as i32) < (y0 + bh) as i32;
                        let is_op = c == 3;
                        let is_top = r == 0 && c < 3;
                        let bg = if hov {
                            0x38BDF8
                        } else if is_op {
                            0x2563EB
                        } else if is_top {
                            0x334155
                        } else {
                            0x1E293B
                        };
                        fb.fill_rounded_rect(x0, y0, bw, bh, 10, bg, if hov || is_op { 235 } else { 195 });
                        fb.draw_rounded_border(x0, y0, bw, bh, 10, 0xCBD5E1, if is_op { 90 } else { 40 });
                        let kw = measure_aa_str(CALC_KEYS[r][c]);
                        draw_str(fb, x0 + (bw.saturating_sub(kw)) / 2, y0 + 11, CALC_KEYS[r][c], 0xFFFFFF);
                    }
                }
            }
            4 => {
                // Window 4: 2-Pane Notlar, Gercek Donanim Ozeti & Paint Studio (my-modern-os style!)
                let side_w = 124usize;
                fb.fill_rect(wx + 1, wy + 30, side_w, wh.saturating_sub(31), 0x090F22, 120);
                fb.fill_rect(wx + side_w + 1, wy + 30, 1, wh.saturating_sub(31), 0xCBD5E1, 40);
                draw_str(fb, wx + 12, wy + 40, "NOTLAR", pal.text_dim);

                let tabs = [
                    ("Genel Notlar", 0u8, 58usize),
                    ("Bu Makine", 1u8, 88usize),
                    ("Paint Studio", 2u8, 118usize),
                ];
                for &(tlbl, tid, ty_off) in &tabs {
                    let act = st.notes_tab == tid;
                    fb.fill_rounded_rect(wx + 6, wy + ty_off, side_w - 12, 24, 7, if act { 0x2563EB } else { 0x1E293B }, if act { 215 } else { 120 });
                    draw_str(fb, wx + 14, wy + ty_off + 4, tlbl, if act { 0xFFFFFF } else { pal.text_dim });
                }
                fb.fill_rounded_rect(wx + 6, wy + 160, side_w - 12, 24, 7, 0x334155, 185);
                draw_str(fb, wx + 18, wy + 164, if st.notes_tab == 2 { "Tuvali Sil" } else { "Notu Sil" }, pal.text);

                let rx = wx + side_w + 14;
                let rw = ww.saturating_sub(side_w + 28);
                if st.notes_tab == 0 {
                    draw_str(fb, rx, wy + 38, "Hizli Notlarim (Klavyeyle Yazin):", pal.accent);
                    fb.fill_rounded_rect(rx, wy + 62, rw, wh.saturating_sub(78), 10, 0x0A1022, 195);
                    fb.draw_rounded_border(rx, wy + 62, rw, wh.saturating_sub(78), 10, 0xCBD5E1, 50);
                    for row in 0..6usize {
                        let ls = st.notes.line_str(row);
                        draw_str(fb, rx + 12, wy + 72 + row * 24, ls, pal.text);
                        if focused && row == st.notes.cur_line {
                            let cx = rx + 12 + measure_aa_str(ls) + 2;
                            fb.fill_rect(cx, wy + 72 + row * 24, 2, 15, pal.accent, 235);
                        }
                    }
                } else if st.notes_tab == 1 {
                    draw_str(fb, rx, wy + 38, "Bu Bilgisayarin Gercek Donanim Raporu:", 0x34D399);
                    fb.fill_rounded_rect(rx, wy + 62, rw, wh.saturating_sub(78), 10, 0x0A1022, 200);
                    fb.draw_rounded_border(rx, wy + 62, rw, wh.saturating_sub(78), 10, 0xCBD5E1, 50);
                    draw_str(fb, rx + 12, wy + 74, st.cpu_brand_str(), 0xFFFFFF);
                    draw_str(fb, rx + 12, wy + 98, st.mobo_name, 0x38BDF8);
                    let mut mb1 = [0u8; 28];
                    draw_str(fb, rx + 12, wy + 122, "UEFI Fiziksel RAM :", pal.text_dim);
                    draw_str(fb, rx + 150, wy + 122, fmt_bytes(st.mem.total_kb * 1024, &mut mb1), 0x34D399);
                    for di in 0..st.disk_count.min(3) {
                        let mut db = [0u8; 28];
                        let ds = fmt_bytes(st.disks[di].total_bytes, &mut db);
                        draw_str(fb, rx + 12, wy + 148 + di * 24, st.disks[di].label_str(), 0xFACC15);
                        draw_str(fb, rx + 150, wy + 148 + di * 24, ds, pal.text);
                    }
                } else {
                    draw_str(fb, rx, wy + 38, "Paint Studio (32x16 Piksel Tuvali):", pal.accent);
                    fb.fill_rect(rx, wy + 64, 320, 128, 0x090D18, 255);
                    fb.draw_border_rect(rx, wy + 64, 320, 128, pal.accent, 140);
                    for py in 0..16usize {
                        for px in 0..32usize {
                            let col = st.paint_grid[py * 32 + px];
                            if col != 0 {
                                fb.fill_rect(rx + px * 10, wy + 64 + py * 8, 10, 8, col, 255);
                            }
                        }
                    }
                    for si in 0..8usize {
                        let sx = rx + si * 38;
                        fb.fill_rounded_rect(sx, wy + 202, 34, 20, 5, ACCENT_SWATCHES[si], 245);
                        if si == st.paint_color {
                            fb.draw_rounded_border(sx, wy + 202, 34, 20, 5, 0xFFFFFF, 255);
                        }
                    }
                }
            }
            _ => {
                // Kisisellestir (Window 5) — 100% matched to hit_settings_btn!
                draw_str(fb, bx, by, "Gorunum Modu (Dogrudan Secin)", pal.text);
                let bw = ww.saturating_sub(32);
                let seg_w = (bw.saturating_sub(12)) / 3;
                let modes = [
                    ("Karanlik", st.mode == ThemeMode::Dark),
                    ("Aydinlik", st.mode == ThemeMode::Light),
                    ("Cam", st.mode == ThemeMode::Glass),
                ];
                for (mi, &(lbl, active)) in modes.iter().enumerate() {
                    let mx = bx + mi * (seg_w + 6);
                    fb.fill_rounded_rect(mx, wy + 66, seg_w, 30, 10, if active { 0x2563EB } else { 0x1E293B }, if active { 235 } else { 175 });
                    fb.draw_rounded_border(mx, wy + 66, seg_w, 30, 10, if active { 0x60A5FA } else { 0xCBD5E1 }, if active { 180 } else { 45 });
                    let lw = measure_aa_str(lbl);
                    draw_str(fb, mx + (seg_w.saturating_sub(lw)) / 2, wy + 73, lbl, 0xFFFFFF);
                }

                // 2x2 Visual Wallpaper Preview Cards
                draw_str(fb, bx, wy + 106, "Duvar Kagidi (3D Aurora & Temalar)", pal.text);
                let cw = (bw.saturating_sub(10)) / 2;
                let w_cards: [(&str, u32, u32); 4] = [
                    ("Aurora 3D Isik", 0x38BDF8, 0xA855F7),
                    ("Gun Batimi", 0xF43F5E, 0x9333EA),
                    ("Zumrut Gece", 0x10B981, 0x0EA5E9),
                    ("Derin Okyanus", 0x1D4ED8, 0x0F172A),
                ];
                let cur_w = wall_to_idx(st.wall) as usize;
                for (wi, &(wname, c_left, c_right)) in w_cards.iter().enumerate() {
                    let col = wi % 2;
                    let row = wi / 2;
                    let cx = bx + col * (cw + 10);
                    let cy = wy + 126 + row * 48;
                    fb.fill_rounded_rect(cx, cy, cw, 40, 10, c_left, 195);
                    fb.fill_rounded_rect(cx + cw / 3, cy, cw - cw / 3, 40, 10, c_right, 185);
                    let is_cur = wi == cur_w;
                    fb.draw_rounded_border(cx, cy, cw, 40, 10, if is_cur { 0xF472B6 } else { 0xCBD5E1 }, if is_cur { 245 } else { 55 });
                    draw_str(fb, cx + 12, cy + 12, wname, 0xFFFFFF);
                }

                // 8 Clickable Live Accent Color Swatches!
                let sw = (bw.saturating_sub(21)) / 8;
                for si in 0..8usize {
                    let sx = bx + si * (sw + 3);
                    fb.fill_rounded_rect(sx, wy + 228, sw, 24, 7, ACCENT_SWATCHES[si], 235);
                    if si == st.accent_idx {
                        fb.draw_rounded_border(sx, wy + 228, sw, 24, 7, 0xFFFFFF, 255);
                    }
                }

                // Clickable Glass Blur Toggle Pill at wy+262!
                fb.fill_rounded_rect(bx, wy + 264, bw, 30, 9, if st.settings.blur_enabled { 0x065F46 } else { 0x1E293B }, 200);
                fb.draw_rounded_border(bx, wy + 264, bw, 30, 9, if st.settings.blur_enabled { 0x34D399 } else { 0xCBD5E1 }, 110);
                draw_str(
                    fb,
                    bx + 14,
                    wy + 271,
                    if st.settings.blur_enabled {
                        "Cam Bulanikligi (Frosted Blur): ACIK  (Tikla Kapat)"
                    } else {
                        "Cam Bulanikligi (Frosted Blur): KAPALI (Tikla Ac)"
                    },
                    0xFFFFFF,
                );
            }
        }
    }
}

fn draw_spotlight(fb: &mut Framebuffer, st: &DesktopState, pal: &ThemeColors, draw_str: DrawStrFn) {
    if !st.spotlight_open {
        return;
    }
    let sw = 420usize;
    let sh = 200usize;
    let sx = fb.width.saturating_sub(sw) / 2;
    let sy = 76usize;
    draw_glass_panel(fb, sx, sy, sw, sh, 14, pal.panel_bg, 230, pal.accent, true, st.settings.blur_enabled);
    draw_str(fb, sx + 18, sy + 14, "Aurora Hizli Baslatici (Tiklayarak Calistir)", pal.accent);
    fb.fill_rect(sx + 14, sy + 36, sw - 28, 1, pal.border, 90);
    let items = [
        "1. Bu Bilgisayar — Gercek Disk & Dosya Gezgini",
        "2. Sistem Izleyici — Gercek CPU & UEFI RAM",
        "3. HELLO64.EXE  — Win64 PE32+ Uygulamasi Calistir",
        "4. HELLO32.EXE  — WoW64 32-bit Uygulamasi Calistir",
        "5. MSGBOX64.EXE — user32!MessageBoxA Penceresi",
    ];
    for (i, &lbl) in items.iter().enumerate() {
        let ry = sy + 44 + i * 28;
        let hov = (st.mouse.x as i32) >= (sx + 14) as i32
            && (st.mouse.x as i32) < (sx + sw - 14) as i32
            && (st.mouse.y as i32) >= ry as i32
            && (st.mouse.y as i32) < (ry + 25) as i32;
        fb.fill_rounded_rect(sx + 14, ry, sw - 28, 25, 7, if hov { 0x2563EB } else { 0x0E152B }, if hov { 210 } else { 150 });
        draw_str(fb, sx + 24, ry + 5, lbl, 0xFFFFFF);
    }
}

fn draw_context_menu(fb: &mut Framebuffer, st: &DesktopState, pal: &ThemeColors, draw_str: DrawStrFn) {
    if !st.ctx_menu.open {
        return;
    }
    let cx = st.ctx_menu.x.max(0) as usize;
    let cy = st.ctx_menu.y.max(0) as usize;
    let cw = CTX_W as usize;
    let ch = (CTX_ITEMS as i32 * CTX_ITEM_H + 8) as usize;
    draw_glass_panel(fb, cx, cy, cw, ch, 10, pal.panel_bg, 230, pal.accent, true, st.settings.blur_enabled);
    for i in 0..CTX_ITEMS {
        let iy = cy + 4 + i * (CTX_ITEM_H as usize);
        let hov = st.ctx_menu.hit_item(st.mouse.x as i32, st.mouse.y as i32) == Some(i);
        if hov {
            fb.fill_rounded_rect(cx + 4, iy, cw - 8, (CTX_ITEM_H - 2) as usize, 6, pal.accent, 130);
        }
        draw_str(fb, cx + 14, iy + 6, DeskCtxMenu::item_label(i), pal.text);
    }
}

fn draw_dock(fb: &mut Framebuffer, st: &DesktopState, pal: &ThemeColors, draw_str: DrawStrFn) {
    let (dx, dy, dw, dh) = dock_bounds(fb.width as i32, fb.height as i32);
    let is_glass = st.mode == ThemeMode::Glass;
    draw_glass_panel(
        fb,
        dx.max(0) as usize,
        dy.max(0) as usize,
        dw.max(0) as usize,
        dh.max(0) as usize,
        18,
        pal.panel_bg,
        if is_glass { 165 } else { pal.panel_alpha },
        pal.border,
        is_glass,
        st.settings.blur_enabled,
    );

    let dock_colors: [u32; 8] = [
        0xE2E8F0, // 0: Terminal (White)
        0x38BDF8, // 1: Bu Bilgisayar (Cyan)
        0x34D399, // 2: Sistem Izleyici (Emerald)
        0xF43F5E, // 3: Calculator (Rose)
        0xFACC15, // 4: Notes & Paint (Yellow)
        0xA855F7, // 5: Settings (Violet)
        0x60A5FA, // 6: Theme (Sky)
        0xF87171, // 7: Shell (Coral)
    ];

    for i in 0..DOCK_ITEMS {
        let (ix, iy, iw, ih) = dock_item_rect(fb.width as i32, fb.height as i32, i);
        let (ux, uy, uw, uh) = (ix.max(0) as usize, iy.max(0) as usize, iw.max(0) as usize, ih.max(0) as usize);
        let hovered = (st.mouse.x as i32) >= ix
            && (st.mouse.x as i32) < ix + iw
            && (st.mouse.y as i32) >= iy
            && (st.mouse.y as i32) < iy + ih;
        if hovered {
            fb.fill_rounded_rect(ux, uy, uw, uh, 11, pal.accent, 135);
            fb.draw_rounded_border(ux, uy, uw, uh, 11, 0xFFFFFF, 145);
            // Floating glass tooltip pill above hovered dock icon!
            let lbl = dock_label(i);
            let tw = measure_aa_str(lbl) + 20;
            let tx = (ux + uw / 2).saturating_sub(tw / 2);
            let ty = (dy.max(32) as usize).saturating_sub(30);
            fb.fill_rounded_rect(tx, ty, tw, 24, 9, pal.panel_bg, 225);
            fb.draw_rounded_border(tx, ty, tw, 24, 9, pal.accent, 135);
            draw_str(fb, tx + 10, ty + 4, lbl, pal.text);
        } else {
            fb.fill_rounded_rect(ux, uy, uw, uh, 11, 0x0E1528, 160);
            fb.draw_rounded_border(ux, uy, uw, uh, 11, 0xCBD5E1, 45);
        }
        let icol = dock_colors[i % 8];
        draw_icon_aa(fb, ux + (uw.saturating_sub(ICON_AA_SIZE)) / 2, uy + (uh.saturating_sub(ICON_AA_SIZE)) / 2, i, icol);

        if i < WIN_COUNT && st.wm.wins[i].open {
            // Sleek glowing pill indicator under running Dock apps
            fb.fill_rounded_rect(ux + uw / 2 - 4, uy + uh + 2, 8, 3, 1, icol, 255);
        }
        // macOS-style subtle vertical separator between apps (0..5) and system actions (6..7)
        if i == 5 {
            fb.fill_rect(ux + uw + 5, uy + 6, 1, uh.saturating_sub(12), 0xCBD5E1, 55);
        }
    }
}

pub fn render_boot_splash(fb: &mut Framebuffer, progress_pct: usize, stage: &str, draw_str: DrawStrFn) {
    fb.draw_aurora_wallpaper(false, true, 0);
    let cw = 360usize;
    let ch = 156usize;
    let cx = fb.width.saturating_sub(cw) / 2;
    let cy = fb.height.saturating_sub(ch) / 2;
    draw_glass_panel(fb, cx, cy, cw, ch, 16, 0x0F172A, 215, 0x38BDF8, true, true);
    let t1 = "AuroraOS 4.5 — Liquid Glass";
    draw_str(fb, cx + (cw.saturating_sub(measure_aa_str(t1))) / 2, cy + 28, t1, 0x38BDF8);
    let t2 = "Pure Rust x86_64 NT/Win64 OS";
    draw_str(fb, cx + (cw.saturating_sub(measure_aa_str(t2))) / 2, cy + 52, t2, 0xCBD5E1);
    let bw = cw - 64;
    let bx = cx + 32;
    let by = cy + 88;
    fb.fill_rounded_rect(bx, by, bw, 10, 5, 0x1E293B, 220);
    let fill = (bw * progress_pct.min(100)) / 100;
    if fill > 4 {
        fb.fill_rounded_rect(bx, by, fill, 10, 5, 0x38BDF8, 245);
    }
    draw_str(fb, bx, cy + 112, stage, 0x94A3B8);
    fb.present();
}

pub fn render_desktop(fb: &mut Framebuffer, st: &DesktopState, vendor: &str, draw_str: DrawStrFn) {
    let mut pal = palette(st.mode);
    pal.accent = ACCENT_SWATCHES[st.accent_idx % ACCENT_SWATCHES.len()];
    fb.draw_aurora_wallpaper(st.mode == ThemeMode::Dark, st.mode == ThemeMode::Glass, wall_to_idx(st.wall));

    draw_shortcuts(fb, st, &pal, draw_str);
    draw_windows(fb, st, &pal, vendor, draw_str);
    draw_topbar(fb, st, &pal, draw_str);
    draw_dock(fb, st, &pal, draw_str);
    draw_spotlight(fb, st, &pal, draw_str);
    draw_context_menu(fb, st, &pal, draw_str);

    if st.quick_panel_open {
        let qw = 252usize;
        let qh = 228usize;
        let qx = fb.width.saturating_sub(qw) / 2;
        let qy = 38usize;
        draw_glass_panel(fb, qx, qy, qw, qh, 12, pal.panel_bg, 232, pal.accent, true, st.settings.blur_enabled);
        let rtc = read_rtc();
        let mut dt = [b'0'; 10];
        dt[0] = b'2'; dt[1] = b'0';
        dt[2] = b'0' + ((rtc.year % 100) / 10) as u8;
        dt[3] = b'0' + (rtc.year % 10) as u8;
        dt[4] = b'-';
        dt[5] = b'0' + (rtc.month / 10) % 10;
        dt[6] = b'0' + rtc.month % 10;
        dt[7] = b'-';
        dt[8] = b'0' + (rtc.day / 10) % 10;
        dt[9] = b'0' + rtc.day % 10;
        let dts = core::str::from_utf8(&dt).unwrap_or("2026-01-01");
        draw_str(fb, qx + 16, qy + 12, "Aurora Quick Center", pal.accent);
        draw_str(fb, qx + 16, qy + 34, dts, pal.text);
        draw_str(fb, qx + 110, qy + 34, vendor, pal.text_dim);
        fb.fill_rect(qx + 12, qy + 54, qw - 24, 1, pal.border, 90);
        // 7-column Mini Calendar Grid with Today highlighted!
        draw_str(fb, qx + 16, qy + 62, "Mo  Tu  We  Th  Fr  Sa  Su", pal.text_dim);
        for d in 1..=31u8 {
            let idx = (d - 1) as usize;
            let col = idx % 7;
            let row = idx / 7;
            let cx = qx + 16 + col * 32;
            let cy = qy + 82 + row * 24;
            if d == rtc.day {
                fb.fill_rounded_rect(cx - 3, cy - 2, 22, 18, 5, pal.accent, 230);
            }
            let mut db = [b'0'; 2];
            db[0] = if d >= 10 { b'0' + (d / 10) } else { b' ' };
            db[1] = b'0' + (d % 10);
            let ds = core::str::from_utf8(&db).unwrap_or(" 1");
            draw_str(fb, cx, cy, ds, if d == rtc.day { 0x091022 } else { pal.text });
        }
        draw_str(fb, qx + 16, qy + 206, "AuroraOS 4.5 | Click Clock", pal.text_dim);
    }

    if st.toast.active {
        let lbl = st.toast.label();
        if !lbl.is_empty() {
            let tw = measure_aa_str(lbl) + 28;
            let tx = (fb.width.saturating_sub(tw)) / 2;
            draw_glass_panel(fb, tx, 44, tw, 30, 12, pal.panel_bg, 215, pal.accent, true, st.settings.blur_enabled);
            draw_str(fb, tx + 14, 51, lbl, pal.text);
        }
    }

    if has_modal() {
        let (title, body) = modal_texts();
        let mw = 420usize;
        let mh = 140usize;
        let mx = fb.width.saturating_sub(mw) / 2;
        let my = fb.height.saturating_sub(mh) / 2;
        draw_glass_panel(fb, mx, my, mw, mh, 12, pal.panel_bg, 235, pal.accent, true, st.settings.blur_enabled);
        fb.fill_rounded_rect(mx + 14, my + 12, 10, 10, 5, 0xFF5F56, 255);
        draw_str(fb, mx + 34, my + 9, title, pal.accent);
        fb.fill_rect(mx + 12, my + 32, mw - 24, 1, pal.border, 90);
        draw_str(fb, mx + 20, my + 52, body, pal.text);
        let bx = mx + (mw - 176) / 2;
        fb.fill_rounded_rect(bx, my + 92, 176, 30, 8, pal.accent, 230);
        draw_str(fb, bx + 18, my + 100, "[ OK - Click/Key ]", 0x091022);
    }

    if st.locked {
        // Full-screen Frosted Glass Lock Screen!
        if st.settings.blur_enabled {
            fb.blur_rect(0, 0, fb.width, fb.height);
        }
        fb.fill_rect(0, 0, fb.width, fb.height, 0x050814, 155);
        let lw = 340usize;
        let lh = 160usize;
        let lx = fb.width.saturating_sub(lw) / 2;
        let ly = fb.height.saturating_sub(lh) / 2;
        draw_glass_panel(fb, lx, ly, lw, lh, 16, pal.panel_bg, 225, pal.accent, true, false);
        draw_str(fb, lx + 82, ly + 26, "AuroraOS 4.5 Locked", pal.accent);
        let rtc = read_rtc();
        let mut clk = [b'0'; 8];
        clk[0] = b'0' + (rtc.hour / 10) % 10;
        clk[1] = b'0' + rtc.hour % 10;
        clk[2] = b':';
        clk[3] = b'0' + (rtc.min / 10) % 10;
        clk[4] = b'0' + rtc.min % 10;
        clk[5] = b':';
        clk[6] = b'0' + (rtc.sec / 10) % 10;
        clk[7] = b'0' + rtc.sec % 10;
        let cs = core::str::from_utf8(&clk).unwrap_or("00:00:00");
        draw_str(fb, lx + 138, ly + 62, cs, pal.text);
        fb.fill_rounded_rect(lx + 65, ly + 102, 210, 32, 9, pal.accent, 225);
        draw_str(fb, lx + 86, ly + 111, "Click or Key to Unlock", 0x091022);
    }

    st.mouse.draw_cursor(fb);
}
