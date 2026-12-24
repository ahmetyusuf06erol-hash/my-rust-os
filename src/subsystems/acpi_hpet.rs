const HPET_BASE: usize = 0xFED00000;
const HPET_CAPABILITIES: usize = HPET_BASE + 0x00;
const HPET_GENERAL_CONFIG: usize = HPET_BASE + 0x10;
const HPET_GENERAL_STATUS: usize = HPET_BASE + 0x20;
const HPET_PERIODIC_TIMER0: usize = HPET_BASE + 0x30;

const HPET_CAPABILITIES_ID: u64 = 0x8000000000000000;
const HPET_CAPABILITIES_PERIODIC_TIMER: u64 = 0x0000000000000001;

const HPET_GENERAL_CONFIG_ENABLE: u64 = 0x0000000000000001;

const FEMTOSECONDS_PER_NANOSECOND: u64 = 1_000_000;

fn read_u64(addr: usize) -> u64 {
    unsafe { core::ptr::read_volatile(addr as *const u64) }
}

fn write_u64(addr: usize, value: u64) {
    unsafe { core::ptr::write_volatile(addr as *mut u64, value) }
}

fn hpet_enabled() -> bool {
    (read_u64(HPET_GENERAL_CONFIG) & HPET_GENERAL_CONFIG_ENABLE) != 0
}

fn hpet_periodic_timer_enabled() -> bool {
    (read_u64(HPET_CAPABILITIES) & HPET_CAPABILITIES_PERIODIC_TIMER) != 0
}

fn femtoseconds_to_nanoseconds(femtoseconds: u64) -> u64 {
    femtoseconds / FEMTOSECONDS_PER_NANOSECOND
}

fn get_hpet_tick_rate() -> Option<u64> {
    if hpet_enabled() && hpet_periodic_timer_enabled() {
        Some(read_u64(HPET_PERIODIC_TIMER0))
    } else {
        None
    }
}

fn get_hpet_tick_ns() -> Option<u64> {
    get_hpet_tick_rate().map(|tick_rate| femtoseconds_to_nanoseconds(tick_rate))
}

fn main() {
    if let Some(tick_ns) = get_hpet_tick_ns() {
        // println!("HPET tick rate: {} ns", tick_ns);
    } else {
        // println!("HPET not enabled or periodic timer not available");
    }
}
