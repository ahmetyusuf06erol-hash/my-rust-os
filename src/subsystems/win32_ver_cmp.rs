use core::cmp::Ordering;

fn compare_ver(a_maj: u32, a_min: u32, a_bld: u32, b_maj: u32, b_min: u32, b_bld: u32) -> i8 {
    match a_maj.cmp(&b_maj) {
        Ordering::Less => -1,
        Ordering::Greater => 1,
        Ordering::Equal => match a_min.cmp(&b_min) {
            Ordering::Less => -1,
            Ordering::Greater => 1,
            Ordering::Equal => match a_bld.cmp(&b_bld) {
                Ordering::Less => -1,
                Ordering::Greater => 1,
                Ordering::Equal => 0,
            },
        },
    }
}
