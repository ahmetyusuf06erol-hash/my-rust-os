use core::sync::atomic::{AtomicBool, Ordering, AtomicU8};

static WIFI_ENABLED: AtomicBool = AtomicBool::new(false);
static BLUETOOTH_ENABLED: AtomicBool = AtomicBool::new(false);
static NIGHT_LIGHT_ENABLED: AtomicBool = AtomicBool::new(false);
static GLASS_MODE_ENABLED: AtomicBool = AtomicBool::new(false);
static VOLUME: AtomicU8 = AtomicU8::new(50);
static BRIGHTNESS: AtomicU8 = AtomicU8::new(50);

/// Toggles the Wi-Fi state.
pub fn toggle_wifi() {
    WIFI_ENABLED.store(!WIFI_ENABLED.load(Ordering::SeqCst), Ordering::SeqCst);
}

/// Toggles the Bluetooth state.
pub fn toggle_bluetooth() {
    BLUETOOTH_ENABLED.store(!BLUETOOTH_ENABLED.load(Ordering::SeqCst), Ordering::SeqCst);
}

/// Toggles the Night Light state.
pub fn toggle_night_light() {
    NIGHT_LIGHT_ENABLED.store(!NIGHT_LIGHT_ENABLED.load(Ordering::SeqCst), Ordering::SeqCst);
}

/// Toggles the Glass Mode state.
pub fn toggle_glass_mode() {
    GLASS_MODE_ENABLED.store(!GLASS_MODE_ENABLED.load(Ordering::SeqCst), Ordering::SeqCst);
}

/// Sets the volume level.
pub fn set_volume(level: u8) {
    VOLUME.store(level, Ordering::SeqCst);
}

/// Sets the brightness level.
pub fn set_brightness(level: u8) {
    BRIGHTNESS.store(level, Ordering::SeqCst);
}

/// Helper method to get the current Wi-Fi state.
pub fn get_wifi_state() -> bool {
    WIFI_ENABLED.load(Ordering::SeqCst)
}

/// Helper method to get the current Bluetooth state.
pub fn get_bluetooth_state() -> bool {
    BLUETOOTH_ENABLED.load(Ordering::SeqCst)
}
