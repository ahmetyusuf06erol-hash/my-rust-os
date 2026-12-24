const SCROLL_BAR_MIN: u32 = 0;
const SCROLL_BAR_MAX: u32 = 1000;
const SCROLL_BAR_PAGE: u32 = 100;
const SCROLL_BAR_POS: u32 = 500;

/// Clamps the given position within the specified minimum and maximum values.
fn clamp_pos(pos: u32, min: u32, max: u32) -> u32 {
    if pos < min {
        min
    } else if pos > max {
        max
    } else {
        pos
    }
}

/// Calculates the offset of the thumb in pixels based on the current position.
fn thumb_offset_px(pos: u32, min: u32, max: u32, page: u32, thumb_size: u32) -> u32 {
    let range = max - min;
    let thumb_pos = (pos - min) * thumb_size / range;
    thumb_pos
}

/// Converts a position to a thumb offset within a scroll bar.
fn pos_to_thumb_offset(pos: u32, min: u32, max: u32, page: u32, thumb_size: u32) -> u32 {
    let clamped_pos = clamp_pos(pos, min, max);
    thumb_offset_px(clamped_pos, min, max, page, thumb_size)
}

/// Converts a thumb offset to a position within a scroll bar.
fn thumb_offset_to_pos(offset: u32, min: u32, max: u32, page: u32, thumb_size: u32) -> u32 {
    let range = max - min;
    let pos = (offset * range) / thumb_size + min;
    clamp_pos(pos, min, max)
}

fn main() {
    let min = SCROLL_BAR_MIN;
    let max = SCROLL_BAR_MAX;
    let page = SCROLL_BAR_PAGE;
    let pos = SCROLL_BAR_POS;
    let thumb_size = 20;

    let clamped_pos = clamp_pos(pos, min, max);
    let thumb_offset = thumb_offset_px(clamped_pos, min, max, page, thumb_size);

    let thumb_offset_from_pos = pos_to_thumb_offset(pos, min, max, page, thumb_size);
    let pos_from_thumb_offset = thumb_offset_to_pos(thumb_offset, min, max, page, thumb_size);

    // println!("Clamped Position: {}", clamped_pos);
    // println!("Thumb Offset: {}", thumb_offset);
    // println!("Thumb Offset from Position: {}", thumb_offset_from_pos);
    // println!("Position from Thumb Offset: {}", pos_from_thumb_offset);
}
