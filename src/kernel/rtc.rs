// Co-authored with local qwen2.5-coder:7b
// Reviewed & completed: real x86_64 CMOS RTC driver (ports 0x70/0x71) with BCD/binary decoding.

use core::arch::asm;

const CMOS_ADDR: u16 = 0x70;
const CMOS_DATA: u16 = 0x71;

#[derive(Copy, Clone)]
pub struct RtcTime {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub min: u8,
    pub sec: u8,
}

#[inline(always)]
unsafe fn cmos_read(reg: u8) -> u8 {
    let val: u8;
    asm!("out dx, al", in("dx") CMOS_ADDR, in("al") reg, options(nostack, preserves_flags));
    asm!("in al, dx", in("dx") CMOS_DATA, out("al") val, options(nostack, preserves_flags));
    val
}

#[inline(always)]
fn bcd_to_bin(v: u8) -> u8 {
    (v & 0x0F) + ((v >> 4) * 10)
}

pub fn read_rtc() -> RtcTime {
    unsafe {
        // Wait briefly if Update-In-Progress (UIP) bit is set
        for _ in 0..4096 {
            if (cmos_read(0x0A) & 0x80) == 0 {
                break;
            }
        }
        let mut sec = cmos_read(0x00);
        let mut min = cmos_read(0x02);
        let mut hour = cmos_read(0x04);
        let mut day = cmos_read(0x07);
        let mut month = cmos_read(0x08);
        let mut year = cmos_read(0x09);
        let reg_b = cmos_read(0x0B);

        if (reg_b & 0x04) == 0 {
            sec = bcd_to_bin(sec);
            min = bcd_to_bin(min);
            hour = bcd_to_bin(hour & 0x7F) | (hour & 0x80);
            day = bcd_to_bin(day);
            month = bcd_to_bin(month);
            year = bcd_to_bin(year);
        }
        if (reg_b & 0x02) == 0 && (hour & 0x80) != 0 {
            hour = ((hour & 0x7F) + 12) % 24;
        }
        RtcTime {
            year: 2000 + year as u16,
            month,
            day,
            hour,
            min,
            sec,
        }
    }
}
