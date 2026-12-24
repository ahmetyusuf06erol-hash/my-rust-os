/// Rotates `x` right by `n` bits and applies bitwise XOR with `x` rotated right by `n+5` and `n+10` bits.
fn sigma1(x: u32) -> u32 {
    (x.rotate_right(6)) ^ (x.rotate_right(11)) ^ (x.rotate_right(25))
}

/// Rotates `x` right by `n` bits and applies bitwise XOR with `x` rotated right by `n+1` and `n+2` bits.
fn sigma0(x: u32) -> u32 {
    (x.rotate_right(2)) ^ (x.rotate_right(13)) ^ (x.rotate_right(22))
}

/// Applies the SHA-256 sigma1 function to each element in the array.
fn apply_sigma1(arr: &mut [u32]) {
    for x in arr.iter_mut() {
        *x = sigma1(*x);
    }
}

/// Applies the SHA-256 sigma0 function to each element in the array.
fn apply_sigma0(arr: &mut [u32]) {
    for x in arr.iter_mut() {
        *x = sigma0(*x);
    }
}
