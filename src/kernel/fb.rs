// Co-authored with local qwen2.5-coder:7b (enhanced with gradient, borders & rounded alpha panels)

const WALL_W: usize = 320;
const WALL_H: usize = 180;
static WALL_AURORA: &[u8] = include_bytes!("wall_aurora.rgb");

pub struct Framebuffer {
    pub base: *mut u32,
    pub back: *mut u32,
    pub bg_cache: *mut u32,
    pub bg_cache_key: u16,
    pub width: usize,
    pub height: usize,
    pub stride: usize,
}

impl Framebuffer {
    #[inline(always)]
    fn target(&self) -> *mut u32 {
        if self.back.is_null() { self.base } else { self.back }
    }

    /// Blits the RAM backbuffer to live VRAM in one flicker-free pass.
    pub fn present(&mut self) {
        if self.back.is_null() {
            return;
        }
        let total = self.height * self.stride;
        unsafe {
            core::ptr::copy_nonoverlapping(self.back, self.base, total);
        }
    }

    #[inline(always)]
    pub fn put_pixel(&mut self, x: usize, y: usize, color: u32) {
        if x < self.width && y < self.height {
            unsafe {
                self.target().add(y * self.stride + x).write(color & 0x00FF_FFFF);
            }
        }
    }

    #[inline(always)]
    pub fn blend_pixel(&mut self, x: usize, y: usize, color: u32, alpha: u8) {
        if x >= self.width || y >= self.height || alpha == 0 {
            return;
        }
        if alpha == 255 {
            self.put_pixel(x, y, color);
            return;
        }
        unsafe {
            let ptr = self.target().add(y * self.stride + x);
            let dst = ptr.read();
            let a = alpha as u32;
            let inv = 255 - a;

            let sr = (color >> 16) & 0xFF;
            let sg = (color >> 8) & 0xFF;
            let sb = color & 0xFF;

            let dr = (dst >> 16) & 0xFF;
            let dg = (dst >> 8) & 0xFF;
            let db = dst & 0xFF;

            let r = (sr * a + dr * inv) / 255;
            let g = (sg * a + dg * inv) / 255;
            let b = (sb * a + db * inv) / 255;

            ptr.write((r << 16) | (g << 8) | b);
        }
    }

    pub fn fill_rect(&mut self, x: usize, y: usize, w: usize, h: usize, color: u32, alpha: u8) {
        let x_end = x.saturating_add(w).min(self.width);
        let y_end = y.saturating_add(h).min(self.height);
        for py in y..y_end {
            for px in x..x_end {
                self.blend_pixel(px, py, color, alpha);
            }
        }
    }

    /// True smooth rounded rectangle border (zero 90-degree square corners!).
    pub fn draw_rounded_border(&mut self, x: usize, y: usize, w: usize, h: usize, radius: usize, color: u32, alpha: u8) {
        if w < 2 || h < 2 {
            return;
        }
        let r = radius.min(w / 2).min(h / 2);
        let r_out = (r * r) as i64;
        let r_in = if r > 1 { ((r - 1) * (r - 1)) as i64 } else { 0 };
        let x_end = x.saturating_add(w).min(self.width);
        let y_end = y.saturating_add(h).min(self.height);

        for py in y..y_end {
            let dy_top = if py < y + r { (y + r - py) as i64 } else { 0 };
            let dy_bot = if py >= y + h - r { (py - (y + h - r - 1)) as i64 } else { 0 };
            let dy = dy_top.max(dy_bot);

            if dy == 0 {
                self.blend_pixel(x, py, color, alpha);
                if x_end > x + 1 {
                    self.blend_pixel(x_end - 1, py, color, alpha);
                }
            } else {
                for px in x..x_end {
                    let dx_left = if px < x + r { (x + r - px) as i64 } else { 0 };
                    let dx_right = if px >= x + w - r { (px - (x + w - r - 1)) as i64 } else { 0 };
                    let dx = dx_left.max(dx_right);
                    if dx == 0 {
                        if py == y || py + 1 == y_end {
                            self.blend_pixel(px, py, color, alpha);
                        }
                    } else {
                        let d2 = dx * dx + dy * dy;
                        if d2 <= r_out && d2 >= r_in {
                            self.blend_pixel(px, py, color, alpha);
                        }
                    }
                }
            }
        }
    }

    /// Draws a smooth thick line between (x0, y0) and (x1, y1) for glowing telemetry curves.
    pub fn draw_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, color: u32, alpha: u8) {
        let mut x = x0;
        let mut y = y0;
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        for _ in 0..1024 {
            if x >= 0 && y >= 0 {
                self.blend_pixel(x as usize, y as usize, color, alpha);
                self.blend_pixel(x as usize, (y + 1) as usize, color, alpha / 2);
            }
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    pub fn draw_border_rect(&mut self, x: usize, y: usize, w: usize, h: usize, color: u32, alpha: u8) {
        if w == 0 || h == 0 {
            return;
        }
        let x_end = x.saturating_add(w).min(self.width);
        let y_end = y.saturating_add(h).min(self.height);
        for px in x..x_end {
            self.blend_pixel(px, y, color, alpha);
            if y_end > y + 1 {
                self.blend_pixel(px, y_end - 1, color, alpha);
            }
        }
        for py in y..y_end {
            self.blend_pixel(x, py, color, alpha);
            if x_end > x + 1 {
                self.blend_pixel(x_end - 1, py, color, alpha);
            }
        }
    }

    pub fn fill_rounded_rect(&mut self, x: usize, y: usize, w: usize, h: usize, radius: usize, color: u32, alpha: u8) {
        if w == 0 || h == 0 {
            return;
        }
        let r = radius.min(w / 2).min(h / 2);
        let r_sq = (r * r) as i64;
        let x_end = x.saturating_add(w).min(self.width);
        let y_end = y.saturating_add(h).min(self.height);

        for py in y..y_end {
            let dy_top = if py < y + r { (y + r - py) as i64 } else { 0 };
            let dy_bot = if py >= y + h - r { (py - (y + h - r - 1)) as i64 } else { 0 };
            let dy = dy_top.max(dy_bot);

            for px in x..x_end {
                if dy > 0 {
                    let dx_left = if px < x + r { (x + r - px) as i64 } else { 0 };
                    let dx_right = if px >= x + w - r { (px - (x + w - r - 1)) as i64 } else { 0 };
                    let dx = dx_left.max(dx_right);
                    if dx > 0 && dx * dx + dy * dy > r_sq {
                        continue;
                    }
                }
                self.blend_pixel(px, py, color, alpha);
            }
        }
    }

    pub fn draw_gradient_bg(&mut self, top: u32, bottom: u32) {
        let tr = ((top >> 16) & 0xFF) as i32;
        let tg = ((top >> 8) & 0xFF) as i32;
        let tb = (top & 0xFF) as i32;
        let br = ((bottom >> 16) & 0xFF) as i32;
        let bg = ((bottom >> 8) & 0xFF) as i32;
        let bb = (bottom & 0xFF) as i32;
        let h = self.height.max(1) as i32;

        for y in 0..self.height {
            let t = y as i32;
            let r = (tr + (br - tr) * t / h) as u32;
            let g = (tg + (bg - tg) * t / h) as u32;
            let b = (tb + (bb - tb) * t / h) as u32;
            let color = (r << 16) | (g << 8) | b;
            let row = y * self.stride;
            let tgt = self.target();
            for x in 0..self.width {
                unsafe {
                    tgt.add(row + x).write(color);
                }
            }
        }
    }

    /// Silky-smooth bilinear-upscaled 3D Aurora Liquid Glass wallpaper with RAM cache (0 banding, 60 FPS blit!).
    pub fn draw_aurora_wallpaper(&mut self, dark_mode: bool, glass_mode: bool, wall_idx: u8) {
        let key: u16 = ((dark_mode as u16) << 9) | ((glass_mode as u16) << 8) | (wall_idx as u16);
        let total = self.height * self.stride;
        if !self.bg_cache.is_null() && self.bg_cache_key == key {
            unsafe {
                core::ptr::copy_nonoverlapping(self.bg_cache, self.target(), total);
            }
            return;
        }

        let dst = if !self.bg_cache.is_null() { self.bg_cache } else { self.target() };
        let w = self.width.max(1);
        let h = self.height.max(1);
        let is_light = !dark_mode && !glass_mode;

        for y in 0..self.height {
            let fy = (y * (WALL_H - 1) * 256) / h;
            let sy0 = (fy >> 8).min(WALL_H - 1);
            let sy1 = (sy0 + 1).min(WALL_H - 1);
            let wy = (fy & 255) as u32;
            let iwy = 256 - wy;
            let row = y * self.stride;

            for x in 0..self.width {
                let fx = (x * (WALL_W - 1) * 256) / w;
                let sx0 = (fx >> 8).min(WALL_W - 1);
                let sx1 = (sx0 + 1).min(WALL_W - 1);
                let wx = (fx & 255) as u32;
                let iwx = 256 - wx;

                let o00 = (sy0 * WALL_W + sx0) * 3;
                let o10 = (sy0 * WALL_W + sx1) * 3;
                let o01 = (sy1 * WALL_W + sx0) * 3;
                let o11 = (sy1 * WALL_W + sx1) * 3;

                let w00 = iwx * iwy;
                let w10 = wx * iwy;
                let w01 = iwx * wy;
                let w11 = wx * wy;

                let mut r = (WALL_AURORA[o00] as u32 * w00
                    + WALL_AURORA[o10] as u32 * w10
                    + WALL_AURORA[o01] as u32 * w01
                    + WALL_AURORA[o11] as u32 * w11) >> 16;
                let mut g = (WALL_AURORA[o00 + 1] as u32 * w00
                    + WALL_AURORA[o10 + 1] as u32 * w10
                    + WALL_AURORA[o01 + 1] as u32 * w01
                    + WALL_AURORA[o11 + 1] as u32 * w11) >> 16;
                let mut b = (WALL_AURORA[o00 + 2] as u32 * w00
                    + WALL_AURORA[o10 + 2] as u32 * w10
                    + WALL_AURORA[o01 + 2] as u32 * w01
                    + WALL_AURORA[o11 + 2] as u32 * w11) >> 16;

                if is_light {
                    r = (190 + r / 4).min(255);
                    g = (205 + g / 5).min(255);
                    b = (225 + b / 8).min(255);
                } else {
                    match wall_idx % 4 {
                        1 => {
                            let nr = (b + r / 3).min(255);
                            let ng = (g * 3 / 4).min(255);
                            let nb = (r + b / 3).min(255);
                            r = nr; g = ng; b = nb;
                        }
                        2 => {
                            let nr = (r / 2).min(255);
                            let ng = (b * 4 / 5 + g / 4).min(255);
                            let nb = (g + b / 2).min(255);
                            r = nr; g = ng; b = nb;
                        }
                        3 => {
                            let nr = (r * 3 / 5).min(255);
                            let ng = (g + b / 6).min(255);
                            let nb = (b + 12).min(255);
                            r = nr; g = ng; b = nb;
                        }
                        _ => {}
                    }
                    if !glass_mode {
                        r = r * 7 / 10;
                        g = g * 7 / 10;
                        b = b * 7 / 10;
                    }
                }
                let color = (r << 16) | (g << 8) | b;
                unsafe {
                    dst.add(row + x).write(color);
                }
            }
        }
        if !self.bg_cache.is_null() {
            self.bg_cache_key = key;
            unsafe {
                core::ptr::copy_nonoverlapping(self.bg_cache, self.target(), total);
            }
        }
    }

    /// Fast 2-pass frosted-glass box blur directly on the RAM backbuffer!
    pub fn blur_rect(&mut self, x: usize, y: usize, w: usize, h: usize) {
        let x1 = x.saturating_add(w).min(self.width);
        let y1 = y.saturating_add(h).min(self.height);
        if x1 <= x + 4 || y1 <= y + 4 {
            return;
        }
        let tgt = self.target();
        let stride = self.stride;
        // Horizontal 3-tap blur (2 passes)
        for _ in 0..2 {
            for py in y..y1 {
                let row = py * stride;
                for px in (x + 1)..(x1 - 1) {
                    unsafe {
                        let a = tgt.add(row + px - 1).read();
                        let b = tgt.add(row + px).read();
                        let c = tgt.add(row + px + 1).read();
                        let r = (((a >> 16) & 0xFF) + ((b >> 16) & 0xFF) * 2 + ((c >> 16) & 0xFF)) >> 2;
                        let g = (((a >> 8) & 0xFF) + ((b >> 8) & 0xFF) * 2 + ((c >> 8) & 0xFF)) >> 2;
                        let bl = ((a & 0xFF) + (b & 0xFF) * 2 + (c & 0xFF)) >> 2;
                        tgt.add(row + px).write((r << 16) | (g << 8) | bl);
                    }
                }
            }
            // Vertical 3-tap blur
            for py in (y + 1)..(y1 - 1) {
                let row_u = (py - 1) * stride;
                let row_m = py * stride;
                let row_d = (py + 1) * stride;
                for px in x..x1 {
                    unsafe {
                        let a = tgt.add(row_u + px).read();
                        let b = tgt.add(row_m + px).read();
                        let c = tgt.add(row_d + px).read();
                        let r = (((a >> 16) & 0xFF) + ((b >> 16) & 0xFF) * 2 + ((c >> 16) & 0xFF)) >> 2;
                        let g = (((a >> 8) & 0xFF) + ((b >> 8) & 0xFF) * 2 + ((c >> 8) & 0xFF)) >> 2;
                        let bl = ((a & 0xFF) + (b & 0xFF) * 2 + (c & 0xFF)) >> 2;
                        tgt.add(row_m + px).write((r << 16) | (g << 8) | bl);
                    }
                }
            }
        }
    }
}
