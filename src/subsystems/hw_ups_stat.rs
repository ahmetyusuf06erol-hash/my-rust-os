use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

static ON_BATTERY: AtomicBool = AtomicBool::new(false);
static CHARGE_PCT: AtomicU32 = AtomicU32::new(0);
static RUNTIME_MINS: AtomicU32 = AtomicU32::new(0);
static SHOULD_SHUTDOWN: AtomicBool = AtomicBool::new(false);

/// Updates the telemetry with the current state of the UPS.
///
/// # Arguments
///
/// * `on_battery` - Whether the system is currently on battery power.
/// * `charge_pct` - The current battery charge percentage.
/// * `runtime_mins` - The remaining runtime in minutes.
pub fn update_telemetry(on_battery: bool, charge_pct: u32, runtime_mins: u32) {
    ON_BATTERY.store(on_battery, Ordering::Relaxed);
    CHARGE_PCT.store(charge_pct, Ordering::Relaxed);
    RUNTIME_MINS.store(runtime_mins, Ordering::Relaxed);
    if !on_battery && charge_pct < 10 {
        SHOULD_SHUTDOWN.store(true, Ordering::Relaxed);
    } else {
        SHOULD_SHUTDOWN.store(false, Ordering::Relaxed);
    }
}

/// Retrieves the current telemetry data.
///
/// # Returns
///
/// A tuple containing:
/// - `on_battery`: Whether the system is currently on battery power.
/// - `charge_pct`: The current battery charge percentage.
/// - `runtime_mins`: The remaining runtime in minutes.
/// - `should_shutdown`: Whether the system should shut down due to low battery.
pub fn get_telemetry() -> (bool, u32, u32, bool) {
    (
        ON_BATTERY.load(Ordering::Relaxed),
        CHARGE_PCT.load(Ordering::Relaxed),
        RUNTIME_MINS.load(Ordering::Relaxed),
        SHOULD_SHUTDOWN.load(Ordering::Relaxed),
    )
}

/// Checks if the system should shut down due to low battery.
///
/// # Returns
///
/// `true` if the system should shut down, `false` otherwise.
pub fn should_shutdown() -> bool {
    SHOULD_SHUTDOWN.load(Ordering::Relaxed)
}

/// Sets the system to shut down due to low battery.
pub fn set_shutdown() {
    SHOULD_SHUTDOWN.store(true, Ordering::Relaxed);
}
