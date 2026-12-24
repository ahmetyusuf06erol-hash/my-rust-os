import glob
import json
import os
import subprocess
import time
import urllib.request

OLLAMA_URL = "http://127.0.0.1:11434/api/chat"
MODEL = "qwen2.5-coder:14b-instruct-q3_K_M"
ROOT = r"C:\Users\Ahmet\.gemini\antigravity\scratch\my-rust-os"
KERNEL_DIR = os.path.join(ROOT, "src", "kernel")

SYS = (
    "You are a Rust no_std x86_64 OS kernel engineer. "
    "Return ONLY raw Rust code (no markdown fences, no explanations, no std, no alloc, no inline asm). "
    "Use core:: only. Keep every file concise (20-50 lines), clean, and guaranteed to compile in Rust 2021 no_std."
)

TASKS = [
    ("win32_d2d.rs", "Write a Rust no_std Direct2D color & point helper: #[derive(Copy, Clone)] pub struct D2dColor { pub r: u8, pub g: u8, pub b: u8, pub a: u8 } with pub const fn to_argb(&self) -> u32 and pub const fn from_rgb(rgb: u32) -> Self."),
    ("win32_dsound.rs", "Write a Rust no_std DirectSound buffer descriptor: #[derive(Copy, Clone)] pub struct DsBufferDesc { pub size: u32, pub rate: u32, pub channels: u16, pub playing: bool } with pub const fn new(size: u32, rate: u32) -> Self and pub fn play(&mut self) and pub fn stop(&mut self)."),
    ("win32_http.rs", "Write a Rust no_std WinHTTP status code classifier: pub const HTTP_OK: u16 = 200; pub const HTTP_NOT_FOUND: u16 = 404; pub const HTTP_SERVER_ERR: u16 = 500; pub const fn is_success(code: u16) -> bool (200..=299) and pub fn status_text(code: u16) -> &'static str."),
    ("win32_crypto.rs", "Write a Rust no_std Win32 CryptoAPI XOR/CRC32 checksum helper: pub fn crc32(data: &[u8]) -> u32 (standard IEEE 0xEDB88320 polynomial, pure core:: loop)."),
    ("win32_wmi.rs", "Write a Rust no_std WMI hardware info snapshot struct: #[derive(Copy, Clone)] pub struct WmiSystemInfo { pub cpu_cores: u16, pub ram_mb: u32, pub os_build: u32 } with pub const fn aurora_default() -> Self."),
    ("win32_tasksched.rs", "Write a Rust no_std Windows Task Scheduler slot table: #[derive(Copy, Clone)] pub struct SchedTask { pub used: bool, pub id: u32, pub interval_ms: u32, pub last_run: u64 } pub struct TaskSched { tasks: [SchedTask; 8] } with pub const fn new() -> Self, pub fn add(&mut self, id: u32, interval_ms: u32) -> bool, pub fn due_count(&self, now_ms: u64) -> usize."),
    ("win32_reg_types.rs", "Write a Rust no_std Windows Registry value type constants: pub const REG_NONE: u32 = 0; pub const REG_SZ: u32 = 1; pub const REG_BINARY: u32 = 3; pub const REG_DWORD: u32 = 4; pub const REG_QWORD: u32 = 11; pub fn reg_type_name(t: u32) -> &'static str."),
    ("win32_power_cfg.rs", "Write a Rust no_std Windows Power Plan enum: #[derive(Copy, Clone, PartialEq, Eq)] pub enum PowerPlan { PowerSaver, Balanced, HighPerformance } with pub const fn cpu_min_pct(p: PowerPlan) -> u8 and pub const fn cpu_max_pct(p: PowerPlan) -> u8."),
    ("win32_tray.rs", "Write a Rust no_std System Tray notification icon table: #[derive(Copy, Clone)] pub struct TrayIcon { pub used: bool, pub id: u32, pub visible: bool } pub struct TrayTable { icons: [TrayIcon; 8] } with pub const fn new() -> Self, pub fn add(&mut self, id: u32) -> bool, pub fn remove(&mut self, id: u32) -> bool."),
    ("win32_hotkey.rs", "Write a Rust no_std RegisterHotKey table: pub const MOD_ALT: u32 = 1; pub const MOD_CONTROL: u32 = 2; pub const MOD_SHIFT: u32 = 4; #[derive(Copy, Clone)] pub struct HotKey { pub used: bool, pub id: u32, pub mods: u32, pub vk: u16 } pub struct HotKeyTable { keys: [HotKey; 8] } with pub const fn new() -> Self, pub fn register(&mut self, id: u32, mods: u32, vk: u16) -> bool, pub fn match_key(&self, mods: u32, vk: u16) -> Option<u32>."),
    ("nt_kobject.rs", "Write a Rust no_std NT Kernel Dispatcher Header: #[derive(Copy, Clone, PartialEq, Eq)] pub enum ObjType { Process, Thread, Event, Mutant, Timer } #[derive(Copy, Clone)] pub struct DispatcherHeader { pub kind: ObjType, pub signaled: bool } with pub const fn new(kind: ObjType) -> Self."),
    ("nt_spinlock.rs", "Write a Rust no_std Kernel SpinLock using core::sync::atomic::AtomicBool: pub struct KernelSpinLock { locked: core::sync::atomic::AtomicBool } with pub const fn new() -> Self, pub fn try_lock(&self) -> bool, pub fn unlock(&self), pub fn is_locked(&self) -> bool."),
    ("nt_bitmap.rs", "Write a Rust no_std 256-bit RTL_BITMAP helper: pub struct RtlBitmap { words: [u64; 4] } with pub const fn new() -> Self, pub fn set_bit(&mut self, idx: usize), pub fn clear_bit(&mut self, idx: usize), pub fn test_bit(&self, idx: usize) -> bool, pub fn count_set(&self) -> usize."),
    ("nt_ringbuf.rs", "Write a Rust no_std generic fixed 128-byte kernel ring buffer: pub struct ByteRing { buf: [u8; 128], head: usize, tail: usize, len: usize } with pub const fn new() -> Self, pub fn push(&mut self, b: u8) -> bool, pub fn pop(&mut self) -> Option<u8>, pub fn len(&self) -> usize."),
    ("nt_uuid.rs", "Write a Rust no_std Windows GUID/UUID struct: #[derive(Copy, Clone, PartialEq, Eq)] pub struct Guid { pub d1: u32, pub d2: u16, pub d3: u16, pub d4: [u8; 8] } with pub const fn zero() -> Self and pub const fn is_zero(&self) -> bool."),
    ("nt_sysinfo.rs", "Write a Rust no_std NtQuerySystemInformation info class constants: pub const SYS_BASIC_INFO: u32 = 0; pub const SYS_PROCESS_INFO: u32 = 5; pub const SYS_PERF_INFO: u32 = 2; pub fn sysinfo_name(cls: u32) -> &'static str."),
    ("nt_mm_pfn.rs", "Write a Rust no_std NT Page Frame Number (PFN) entry state: #[derive(Copy, Clone, PartialEq, Eq)] pub enum PfnState { Zeroed, Free, Standby, Active, Modified } #[derive(Copy, Clone)] pub struct PfnEntry { pub state: PfnState, pub ref_count: u16 } with pub const fn free() -> Self."),
    ("nt_crash.rs", "Write a Rust no_std Windows BugCheck (BSOD) stop code table: pub const IRQL_NOT_LESS_OR_EQUAL: u32 = 0x0A; pub const PAGE_FAULT_IN_NONPAGED_AREA: u32 = 0x50; pub const CRITICAL_PROCESS_DIED: u32 = 0xEF; pub fn bugcheck_name(code: u32) -> &'static str."),
    ("hw_hid.rs", "Write a Rust no_std USB HID Usage Page constants & mouse/kbd classifier: pub const HID_USAGE_DESKTOP: u16 = 0x01; pub const HID_USAGE_MOUSE: u16 = 0x02; pub const HID_USAGE_KEYBOARD: u16 = 0x06; pub const fn is_pointer_hid(page: u16, usage: u16) -> bool."),
    ("hw_wifi.rs", "Write a Rust no_std 802.11 Wi-Fi scan entry struct: #[derive(Copy, Clone)] pub struct WifiAp { pub rssi: i8, pub channel: u8, pub encrypted: bool } with pub const fn signal_bars(&self) -> u8 (0..=4 based on rssi)."),
    ("hw_bt.rs", "Write a Rust no_std Bluetooth HCI packet type constants: pub const HCI_CMD: u8 = 1; pub const HCI_ACL: u8 = 2; pub const HCI_SCO: u8 = 3; pub const HCI_EVT: u8 = 4; pub fn hci_type_name(t: u8) -> &'static str."),
    ("hw_thermal.rs", "Write a Rust no_std ACPI thermal zone helper: #[derive(Copy, Clone)] pub struct ThermalZone { pub temp_c: i16, pub crit_c: i16 } with pub const fn new(temp_c: i16, crit_c: i16) -> Self and pub const fn is_overheating(&self) -> bool."),
    ("hw_battery.rs", "Write a Rust no_std ACPI battery telemetry struct: #[derive(Copy, Clone)] pub struct BatteryInfo { pub present: bool, pub charging: bool, pub percent: u8 } with pub const fn desktop_ac() -> Self and pub const fn is_low(&self) -> bool."),
    ("hw_tsc_cal.rs", "Write a Rust no_std TSC-to-milliseconds converter: pub struct TscClock { pub mhz: u64 } with pub const fn new(mhz: u64) -> Self, pub const fn cycles_to_us(&self, cycles: u64) -> u64, pub const fn cycles_to_ms(&self, cycles: u64) -> u64."),
    ("ui_context_menu.rs", "Write a Rust no_std Desktop right-click Context Menu state: pub struct ContextMenu { pub open: bool, pub x: i32, pub y: i32, pub item_count: usize } with pub const fn new() -> Self, pub fn show(&mut self, x: i32, y: i32), pub fn hide(&mut self), pub fn hit_item(&self, mx: i32, my: i32) -> Option<usize> (width=140, item_h=24)."),
    ("ui_search.rs", "Write a Rust no_std Spotlight/Start quick-search matcher: pub fn matches_prefix_ci(candidate: &str, query: &str) -> bool (case-insensitive ASCII prefix match using core:: only)."),
    ("ui_slider.rs", "Write a Rust no_std UI Slider widget math: #[derive(Copy, Clone)] pub struct UiSlider { pub x: i32, pub y: i32, pub w: i32, pub value: u8 } with pub const fn new(x: i32, y: i32, w: i32, value: u8) -> Self and pub fn set_from_mouse(&mut self, mx: i32) (maps x..x+w to 0..=100)."),
    ("ui_calendar.rs", "Write a Rust no_std Gregorian calendar helper: pub const fn is_leap_year(year: u16) -> bool and pub const fn days_in_month(year: u16, month: u8) -> u8."),
    ("ui_color_util.rs", "Write a Rust no_std RGB contrast & luminance helper: pub const fn luma(rgb: u32) -> u8 (approx (2*R + 5*G + B)/8) and pub const fn ideal_text_color(bg: u32) -> u32 (0x000000 if luma > 140 else 0xFFFFFF)."),
    ("ui_snap.rs", "Write a Rust no_std Windows-style Aero Snap layout calculator: #[derive(Copy, Clone, PartialEq, Eq)] pub enum SnapZone { None, LeftHalf, RightHalf, Maximize } and pub const fn detect_snap(mx: i32, my: i32, sw: i32) -> SnapZone."),
]


def strip_fences(text: str) -> str:
    s = text.strip()
    if s.startswith("```"):
        lines = s.splitlines()
        if lines and lines[0].startswith("```"):
            lines = lines[1:]
        if lines and lines[-1].strip().startswith("```"):
            lines = lines[:-1]
        s = "\n".join(lines).strip()
    return s + "\n"


def ask_qwen(prompt: str) -> str:
    payload = json.dumps({
        "model": MODEL,
        "stream": False,
        "options": {"num_predict": 650, "temperature": 0.15},
        "messages": [
            {"role": "system", "content": SYS},
            {"role": "user", "content": prompt},
        ],
    }).encode("utf-8")
    req = urllib.request.Request(
        OLLAMA_URL, data=payload, headers={"Content-Type": "application/json"}, method="POST"
    )
    with urllib.request.urlopen(req, timeout=120) as resp:
        return strip_fences(json.loads(resp.read().decode("utf-8"))["message"]["content"])


def rebuild_mod_rs() -> int:
    files = sorted(glob.glob(os.path.join(KERNEL_DIR, "*.rs")))
    mods = [os.path.splitext(os.path.basename(f))[0] for f in files if os.path.basename(f) != "mod.rs"]
    content = "".join(f"#[allow(dead_code)]\npub mod {m};\n" for m in mods)
    with open(os.path.join(KERNEL_DIR, "mod.rs"), "w", encoding="utf-8") as f:
        f.write(content)
    return len(mods)


def main():
    t0 = time.time()
    print(f"[Qwen Factory v2] Generating {len(TASKS)} modules on local {MODEL}...", flush=True)
    for idx, (fname, prompt) in enumerate(TASKS, 1):
        ts = time.time()
        code = ask_qwen(prompt)
        with open(os.path.join(KERNEL_DIR, fname), "w", encoding="utf-8") as f:
            f.write(code)
        print(f"  [{idx:02d}/{len(TASKS)}] {fname} ({len(code)}B) in {time.time()-ts:.2f}s", flush=True)

    total_mods = rebuild_mod_rs()
    print(f"[Qwen Factory v2] Registered {total_mods} modules. Compiling...", flush=True)

    for attempt in range(1, 5):
        res = subprocess.run(
            ["cargo", "build", "--release", "--target", "x86_64-unknown-uefi"],
            cwd=ROOT, capture_output=True, text=True
        )
        if res.returncode == 0:
            print(f"[Qwen Factory v2] BUILD PASSED (0 errors, {total_mods} modules) on attempt {attempt}!", flush=True)
            vdi = subprocess.run(["python", "make_disk.py"], cwd=ROOT, capture_output=True, text=True)
            print(vdi.stdout.strip(), flush=True)
            print(f"[Qwen Factory v2] ALL DONE in {time.time()-t0:.2f}s!", flush=True)
            return

        err_text = res.stderr
        bad_files = set()
        for line in err_text.splitlines():
            if "src\\kernel\\" in line:
                part = line.split("src\\kernel\\")[1].split(":")[0].strip()
                if part.endswith(".rs"):
                    bad_files.add(part)
        print(f"[Qwen Factory v2] Attempt {attempt} failed in {sorted(bad_files)}. Self-fixing locally...", flush=True)
        for bf in sorted(bad_files):
            path = os.path.join(KERNEL_DIR, bf)
            with open(path, "r", encoding="utf-8") as f:
                cur = f.read()
            fix_prompt = (
                f"Fix all Rust no_std compiler errors in {bf}. Return ONLY the complete fixed Rust file.\n\n"
                f"Current code:\n{cur}\n\nCompiler error:\n{err_text[:1800]}"
            )
            fixed = ask_qwen(fix_prompt)
            with open(path, "w", encoding="utf-8") as f:
                f.write(fixed)
            print(f"  [Self-Fix] Patched {bf}", flush=True)

    print("[Qwen Factory v2] Build still has errors after 4 local self-fix rounds.", flush=True)


if __name__ == "__main__":
    main()

