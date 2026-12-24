pub fn avg3_rgb(a: u32, b: u32, c: u32) -> u32 {
    let r = (a >> 16) + (b >> 16) + (c >> 16);
    let g = (a >> 8) & 0xFF + (b >> 8) & 0xFF + (c >> 8) & 0xFF;
    let b = a & 0xFF + b & 0xFF + c & 0xFF;
    (r / 3) << 16 | (g / 3) << 8 | b / 3
}

pub fn blur_row_in_place(row: &mut [u32]) {
    if row.len() < 3 {
        return;
    }
    let mut prev = row[0];
    let mut curr = row[1];
    for i in 1..row.len() - 1 {
        let next = row[i + 1];
        row[i] = avg3_rgb(prev, curr, next);
        prev = curr;
        curr = next;
    }
    row[row.len() - 1] = avg3_rgb(prev, curr, curr);
}
