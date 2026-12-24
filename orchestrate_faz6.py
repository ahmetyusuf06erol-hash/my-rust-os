import json
import os
import re
import time
import urllib.request

OLLAMA_URL = "http://127.0.0.1:11434/api/chat"
MODEL = "qwen2.5-coder:14b-instruct-q3_K_M"

TASKS = [
    {
        "name": "pci",
        "output": os.path.join("src", "kernel", "pci.rs"),
        "prompt": (
            "Write a clean `no_std` Rust x86_64 PCI config space scanner `src/kernel/pci.rs` using `core::arch::asm` (`out dx, eax` and `in eax, dx`). "
            "Ports: `CONFIG_ADDR: u16 = 0xCF8`, `CONFIG_DATA: u16 = 0xCFC`. "
            "Expose `pub fn pci_read_u32(bus: u8, dev: u8, func: u8, offset: u8) -> u32`, "
            "`#[derive(Copy, Clone)] pub struct PciDevice { pub bus: u8, pub dev: u8, pub vendor_id: u16, pub device_id: u16, pub class_code: u8 }`, "
            "and `pub fn scan_bus0(out: &mut [PciDevice; 16]) -> usize` (scanning dev 0..32, func 0, ignoring vendor_id == 0xFFFF). "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "rtc",
        "output": os.path.join("src", "kernel", "rtc.rs"),
        "prompt": (
            "Write a clean `no_std` Rust x86_64 CMOS RTC clock driver `src/kernel/rtc.rs` using `core::arch::asm` (`out dx, al`, `in al, dx`) on ports `0x70` and `0x71`. "
            "Define `#[derive(Copy, Clone)] pub struct RtcTime { pub year: u16, pub month: u8, pub day: u8, pub hour: u8, pub min: u8, pub sec: u8 }`, "
            "helper `fn bcd_to_bin(v: u8) -> u8`, and `pub fn read_rtc() -> RtcTime` reading registers 0x00, 0x02, 0x04, 0x07, 0x08, 0x09 (check reg 0x0B bit 2 for BCD vs binary). "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "pit",
        "output": os.path.join("src", "kernel", "pit.rs"),
        "prompt": (
            "Write a clean `no_std` Rust x86_64 8254 PIT helper `src/kernel/pit.rs` (core only). "
            "Define `pub const PIT_BASE_HZ: u32 = 1_193_182`, `pub fn calc_divisor(target_hz: u32) -> u16` (safe guard against target_hz == 0, clamp to 1..=65535), "
            "and `pub struct PitState { pub hz: u32, pub divisor: u16, pub ticks: u64 }` with `pub const fn new(hz: u32) -> Self` and `pub fn on_tick(&mut self)`. "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "acpi",
        "output": os.path.join("src", "kernel", "acpi.rs"),
        "prompt": (
            "Write a clean `no_std` Rust ACPI header parser `src/kernel/acpi.rs` (core only). "
            "Define `#[repr(C, packed)] #[derive(Copy, Clone)] pub struct RsdpV1 { pub signature: [u8; 8], pub checksum: u8, pub oem_id: [u8; 6], pub revision: u8, pub rsdt_addr: u32 }`, "
            "`#[repr(C, packed)] #[derive(Copy, Clone)] pub struct SdtHeader { pub signature: [u8; 4], pub length: u32, pub revision: u8, pub checksum: u8, pub oem_id: [u8; 6], pub oem_table_id: [u8; 8], pub oem_rev: u32, pub creator_id: u32, pub creator_rev: u32 }`, "
            "and `pub fn validate_checksum(bytes: &[u8]) -> bool` (wrapping sum == 0) + `pub fn is_rsdp_sig(bytes: &[u8]) -> bool` (checks `b\"RSD PTR \"`). "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "apic",
        "output": os.path.join("src", "kernel", "apic.rs"),
        "prompt": (
            "Write a clean `no_std` Rust Local APIC definitions module `src/kernel/apic.rs` (core only). "
            "Define `pub const LAPIC_DEFAULT_BASE: u64 = 0xFEE0_0000`, offsets `REG_ID = 0x20`, `REG_VER = 0x30`, `REG_EOI = 0xB0`, `REG_SVR = 0xF0`, "
            "and `pub struct LocalApic { pub base: u64 }` with `pub const fn new(base: u64) -> Self`, `pub unsafe fn read_reg(&self, off: u32) -> u32`, and `pub unsafe fn write_reg(&self, off: u32, val: u32)` using `read_volatile`/`write_volatile`. "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "wow64",
        "output": os.path.join("src", "kernel", "wow64.rs"),
        "prompt": (
            "Write a clean `no_std` Rust WoW64 32-bit compatibility layer module `src/kernel/wow64.rs` (core only). "
            "Define `#[repr(C)] #[derive(Copy, Clone)] pub struct Wow64Context32 { pub eax: u32, pub ebx: u32, pub ecx: u32, pub edx: u32, pub esi: u32, pub edi: u32, pub ebp: u32, pub esp: u32, pub eip: u32, pub eflags: u32 }`, "
            "`pub const WOW64_CS: u16 = 0x1B`, `pub const WOW64_DS: u16 = 0x23`, "
            "and `impl Wow64Context32 { pub const fn new(entry_eip: u32, stack_esp: u32) -> Self }` + `pub fn is_valid_user32_addr(addr: u32) -> bool` (checks `addr >= 0x0001_0000 && addr < 0x7FFF_0000`). "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "nt_heap",
        "output": os.path.join("src", "kernel", "nt_heap.rs"),
        "prompt": (
            "Write a clean `no_std` Rust Win32 Process Heap tracker `src/kernel/nt_heap.rs` (core only). "
            "Define `#[derive(Copy, Clone)] pub struct HeapBlock { pub ptr: u64, pub size: usize, pub used: bool }`, "
            "`pub struct ProcessHeap { pub blocks: [HeapBlock; 32], pub next_addr: u64 }` with `pub const fn new(base: u64) -> Self`, "
            "`pub fn heap_alloc(&mut self, size: usize) -> Option<u64>` (16-byte aligned), `pub fn heap_free(&mut self, ptr: u64) -> bool`, and `pub fn used_bytes(&self) -> usize`. "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "nt_sync",
        "output": os.path.join("src", "kernel", "nt_sync.rs"),
        "prompt": (
            "Write a clean `no_std` Rust Win32 synchronization primitives module `src/kernel/nt_sync.rs` using `core::sync::atomic::{AtomicBool, Ordering}`. "
            "Define `pub struct EventObject { signaled: AtomicBool, manual_reset: bool }` with `pub const fn new(manual_reset: bool, initial: bool) -> Self`, "
            "`pub fn set_event(&self)`, `pub fn reset_event(&self)`, `pub fn is_signaled(&self) -> bool`, and `pub fn try_wait(&self) -> bool` (auto-resets if `!manual_reset`). "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "nt_file",
        "output": os.path.join("src", "kernel", "nt_file.rs"),
        "prompt": (
            "Write a clean `no_std` Rust Win32 File Descriptor Table `src/kernel/nt_file.rs` (core only). "
            "Define `#[derive(Copy, Clone)] pub struct OpenFile { pub in_use: bool, pub handle: u64, pub pos: usize, pub size: usize, pub path: [u8; 32], pub path_len: usize }`, "
            "`pub struct FileTable { pub files: [OpenFile; 16], pub next_handle: u64 }` with `pub const fn new()`, "
            "`pub fn open(&mut self, path: &str, size: usize) -> Option<u64>`, `pub fn close(&mut self, handle: u64) -> bool`, and `pub fn open_count(&self) -> usize`. "
            "Clamp path copy to 32 bytes safely. Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "nt_gdi",
        "output": os.path.join("src", "kernel", "nt_gdi.rs"),
        "prompt": (
            "Write a clean `no_std` Rust Win32 GDI primitives module `src/kernel/nt_gdi.rs` (core only). "
            "Define `pub type Hdc = u64`, `pub type ColorRef = u32`, "
            "`#[repr(C)] #[derive(Copy, Clone)] pub struct Rect { pub left: i32, pub top: i32, pub right: i32, pub bottom: i32 }`, "
            "`impl Rect { pub const fn new(l: i32, t: i32, r: i32, b: i32) -> Self, pub const fn width(&self) -> i32, pub const fn height(&self) -> i32, pub fn contains(&self, x: i32, y: i32) -> bool }`, "
            "and `pub const fn rgb(r: u8, g: u8, b: u8) -> ColorRef`. "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
]


def strip_fences(text: str) -> str:
    m = re.search(r"```(?:rust|rs)?\s*\n(.*?)```", text, re.S | re.I)
    if m:
        return m.group(1).strip() + "\n"
    return text.strip() + "\n"


def call_ollama(prompt: str) -> str:
    payload = json.dumps(
        {
            "model": MODEL,
            "stream": False,
            "options": {"temperature": 0.2, "num_predict": 650},
            "messages": [{"role": "user", "content": prompt}],
        }
    ).encode("utf-8")
    req = urllib.request.Request(
        OLLAMA_URL,
        data=payload,
        headers={"Content-Type": "application/json"},
    )
    with urllib.request.urlopen(req, timeout=90) as resp:
        data = json.loads(resp.read().decode("utf-8"))
    return data.get("message", {}).get("content", "")


def main() -> None:
    os.makedirs(os.path.join("src", "kernel"), exist_ok=True)
    os.makedirs("workers", exist_ok=True)
    report = {"model": MODEL, "milestone": "faz6_10module_hw_wow64", "tasks": []}
    total_t0 = time.time()

    for task in TASKS:
        t0 = time.time()
        entry = {"name": task["name"], "output": task["output"], "ok": False}
        try:
            raw = call_ollama(task["prompt"])
            code = strip_fences(raw)
            with open(task["output"], "w", encoding="utf-8") as f:
                f.write(code)
            entry["ok"] = True
            entry["bytes"] = len(code.encode("utf-8"))
            entry["lines"] = len(code.splitlines())
        except Exception as exc:
            entry["error"] = str(exc)
        entry["elapsed_sec"] = round(time.time() - t0, 2)
        report["tasks"].append(entry)
        print(f"[{task['name']}] ok={entry['ok']} elapsed={entry['elapsed_sec']}s bytes={entry.get('bytes', 0)}", flush=True)

    report["total_elapsed_sec"] = round(time.time() - total_t0, 2)
    with open(os.path.join("workers", "faz6_report.json"), "w", encoding="utf-8") as f:
        json.dump(report, f, indent=2, ensure_ascii=False)
    print(f"ALL 10 DONE in {report['total_elapsed_sec']}s", flush=True)


if __name__ == "__main__":
    main()

