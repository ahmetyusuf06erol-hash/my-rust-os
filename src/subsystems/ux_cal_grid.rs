use core::num::NonZeroU32;

/// Returns the offset of the first weekday of the given month and year.
/// The offset is the number of days since the start of the week (Monday = 0).
pub fn first_weekday_offset(year: u32, month: u32) -> u32 {
    let days_since_epoch = days_since_epoch(year, month, 1);
    days_since_epoch % 7
}

/// Returns the number of days in the given month and year.
pub fn days_count(year: u32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// Returns the day of the month for a given cell in a grid.
/// The grid is a 7xN grid where each row represents a week.
pub fn cell_day(row: u32, col: u32) -> u32 {
    row * 7 + col + 1
}

/// Returns the total number of days from the epoch (1970-01-01) to the given date.
pub fn days_since_epoch(year: u32, month: u32, day: u32) -> u32 {
    let mut days = 0;
    for y in 1970..year {
        days += if is_leap_year(y) { 366 } else { 365 };
    }
    for m in 1..month {
        days += days_count(year, m);
    }
    days + day
}

/// Checks if the given year is a leap year.
pub fn is_leap_year(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Returns the number of days in a given year.
pub fn days_in_year(year: u32) -> u32 {
    if is_leap_year(year) {
        366
    } else {
        365
    }
}

/// Returns the number of weeks in a given month and year.
pub fn weeks_in_month(year: u32, month: u32) -> u32 {
    (days_count(year, month) + first_weekday_offset(year, month)) / 7 + 1
}
