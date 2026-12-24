/// Maps a coordinate from the source image to the destination image.
///
/// # Arguments
///
/// * `dst` - The destination coordinate.
/// * `dst_len` - The length of the destination image.
/// * `src_len` - The length of the source image.
///
/// # Returns
///
/// The mapped coordinate.
const fn map_coord(dst: usize, dst_len: usize, src_len: usize) -> usize {
    if dst_len == 0 || src_len == 0 {
        0
    } else {
        (dst * src_len + dst_len / 2) / dst_len
    }
}

/// Scales an image from the source to the destination.
///
/// # Arguments
///
/// * `src` - A slice of the source image.
/// * `dst` - A mutable slice of the destination image.
/// * `src_len` - The length of the source image.
/// * `dst_len` - The length of the destination image.
///
/// # Safety
///
/// The caller must ensure that `dst` has enough space to hold the scaled image.
unsafe fn scale_image(src: &[u8], dst: &mut [u8], src_len: usize, dst_len: usize) {
    for i in 0..dst_len {
        let mapped = map_coord(i, dst_len, src_len);
        dst[i] = src[mapped];
    }
}

/// Resizes an image by scaling it up or down.
///
/// # Arguments
///
/// * `src` - A slice of the source image.
/// * `dst` - A mutable slice of the destination image.
/// * `src_len` - The length of the source image.
/// * `dst_len` - The length of the destination image.
///
/// # Safety
///
/// The caller must ensure that `dst` has enough space to hold the resized image.
unsafe fn resize_image(src: &[u8], dst: &mut [u8], src_len: usize, dst_len: usize) {
    for i in 0..dst_len {
        let mapped = map_coord(i, dst_len, src_len);
        dst[i] = src[mapped];
    }
}
