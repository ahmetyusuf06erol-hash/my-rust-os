import json
import os
import re
import time
import urllib.request

OLLAMA_URL = "http://127.0.0.1:11434/api/chat"
MODEL = "qwen2.5-coder:14b-instruct-q3_K_M"

TASKS = [
    {
        "name": "nt_peb",
        "output": os.path.join("src", "kernel", "nt_peb.rs"),
        "prompt": (
            "Write a clean `no_std` Rust module `src/kernel/nt_peb.rs` (core only). "
            "Define `#[repr(C)] #[derive(Copy, Clone)] pub struct Peb64 { pub being_debugged: u8, pub image_base: u64, pub process_id: u32, pub os_major: u32, pub os_minor: u32 }`, "
            "`#[repr(C)] #[derive(Copy, Clone)] pub struct Teb64 { pub self_ptr: u64, pub peb_ptr: u64, pub thread_id: u32, pub last_error: u32 }`, "
            "and `impl Peb64 { pub const fn new(pid: u32, image_base: u64) -> Self }` + `impl Teb64 { pub const fn new(tid: u32, peb_ptr: u64) -> Self }`. "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "nt_handle",
        "output": os.path.join("src", "kernel", "nt_handle.rs"),
        "prompt": (
            "Write a clean `no_std` Rust module `src/kernel/nt_handle.rs` (core only). "
            "Define `#[derive(Copy, Clone, PartialEq, Eq)] pub enum HandleKind { Free, File, Process, Thread, Window, Event }`, "
            "`#[derive(Copy, Clone)] pub struct HandleEntry { pub kind: HandleKind, pub object_id: u64, pub access_mask: u32 }`, "
            "`pub struct HandleTable { pub entries: [HandleEntry; 64] }` with `pub const fn new()`, "
            "`pub fn alloc(&mut self, kind: HandleKind, object_id: u64, access_mask: u32) -> Option<u64>` (returning Windows-style handle `(idx + 1) * 4`), "
            "`pub fn get(&self, handle: u64) -> Option<HandleEntry>`, and `pub fn close(&mut self, handle: u64) -> bool`. "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "nt_registry",
        "output": os.path.join("src", "kernel", "nt_registry.rs"),
        "prompt": (
            "Write a clean `no_std` Rust module `src/kernel/nt_registry.rs` (core only). "
            "Define `#[derive(Copy, Clone)] pub struct RegEntry { pub used: bool, pub key: [u8; 32], pub key_len: usize, pub dword: u32 }`, "
            "`pub struct RegistryHive { pub items: [RegEntry; 16] }` with `pub const fn new()`, "
            "`pub fn set_dword(&mut self, key: &str, val: u32) -> bool`, `pub fn get_dword(&self, key: &str) -> Option<u32>`, and `pub fn count(&self) -> usize`. "
            "Avoid panics when copying key bytes (clamp to 32). "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "nt_error",
        "output": os.path.join("src", "kernel", "nt_error.rs"),
        "prompt": (
            "Write a clean `no_std` Rust module `src/kernel/nt_error.rs` (core only). "
            "Define Win32 error constants: `ERROR_SUCCESS: u32 = 0`, `ERROR_FILE_NOT_FOUND: u32 = 2`, `ERROR_ACCESS_DENIED: u32 = 5`, "
            "`ERROR_INVALID_HANDLE: u32 = 6`, `ERROR_NOT_ENOUGH_MEMORY: u32 = 8`, `ERROR_INVALID_PARAMETER: u32 = 87`, `ERROR_CALL_NOT_IMPLEMENTED: u32 = 120`. "
            "Use `core::sync::atomic::{AtomicU32, Ordering}` for `pub fn set_last_error(code: u32)`, `pub fn get_last_error() -> u32`, and `pub fn error_name(code: u32) -> &'static str`. "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "nt_timer",
        "output": os.path.join("src", "kernel", "nt_timer.rs"),
        "prompt": (
            "Write a clean `no_std` Rust module `src/kernel/nt_timer.rs` (core only). "
            "Define `pub struct SystemClock { pub boot_tsc: u64, pub tsc_mhz: u64 }` with `pub const fn new(boot_tsc: u64, tsc_mhz: u64) -> Self`, "
            "`pub fn elapsed_ticks(&self, now_tsc: u64) -> u64`, and `pub fn uptime_ms(&self, now_tsc: u64) -> u64` (guard against tsc_mhz == 0). "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "nt_env",
        "output": os.path.join("src", "kernel", "nt_env.rs"),
        "prompt": (
            "Write a clean `no_std` Rust module `src/kernel/nt_env.rs` (core only). "
            "Define `#[derive(Copy, Clone)] pub struct EnvVar { pub key: &'static str, pub val: &'static str }`, "
            "`pub const DEFAULT_ENV: [EnvVar; 4]` with `OS=AuroraOS_NT`, `SYSTEMROOT=C:\\Windows`, `PATH=C:\\APPS`, `PROCESSOR_ARCHITECTURE=AMD64`, "
            "and `pub fn get_env(key: &str) -> Option<&'static str>` using `eq_ignore_ascii_case`. "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "pe_export",
        "output": os.path.join("src", "kernel", "pe_export.rs"),
        "prompt": (
            "Write a clean `no_std` Rust module `src/kernel/pe_export.rs` (core only). "
            "Define `#[derive(Copy, Clone)] pub struct ExportDirInfo { pub num_functions: u32, pub num_names: u32, pub addr_of_funcs: u32, pub addr_of_names: u32, pub addr_of_ordinals: u32 }` "
            "and `pub fn parse_export_dir(image: &[u8], export_rva: usize) -> Result<ExportDirInfo, &'static str>` reading standard PE IMAGE_EXPORT_DIRECTORY fields at offsets 20, 24, 28, 32, 36 with safe bounds checks. "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "nt_window",
        "output": os.path.join("src", "kernel", "nt_window.rs"),
        "prompt": (
            "Write a clean `no_std` Rust module `src/kernel/nt_window.rs` (core only). "
            "Define `pub type Hwnd = u64`, `#[derive(Copy, Clone)] pub struct Win32Window { pub hwnd: Hwnd, pub x: usize, pub y: usize, pub w: usize, pub h: usize, pub visible: bool, pub title: [u8; 32], pub title_len: usize }`, "
            "`pub struct WindowTable { pub wins: [Option<Win32Window>; 16], pub next_hwnd: Hwnd }` with `pub const fn new()`, "
            "`pub fn create_window(&mut self, title: &str, x: usize, y: usize, w: usize, h: usize) -> Option<Hwnd>`, `pub fn destroy_window(&mut self, hwnd: Hwnd) -> bool`, and `pub fn count(&self) -> usize`. "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "nt_event",
        "output": os.path.join("src", "kernel", "nt_event.rs"),
        "prompt": (
            "Write a clean `no_std` Rust module `src/kernel/nt_event.rs` (core only). "
            "Define Win32 message constants `WM_NULL: u32 = 0`, `WM_CREATE: u32 = 1`, `WM_DESTROY: u32 = 2`, `WM_PAINT: u32 = 0x0F`, `WM_QUIT: u32 = 0x12`, `WM_KEYDOWN: u32 = 0x100`, "
            "`#[derive(Copy, Clone)] pub struct WinMsg { pub hwnd: u64, pub msg: u32, pub wparam: u64, pub lparam: u64 }`, "
            "and ring-buffer `pub struct MsgQueue { buf: [WinMsg; 32], head: usize, tail: usize, len: usize }` with `pub const fn new()`, `pub fn post(&mut self, m: WinMsg) -> bool`, `pub fn pop(&mut self) -> Option<WinMsg>`, and `pub fn len(&self) -> usize`. "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "nt_mem",
        "output": os.path.join("src", "kernel", "nt_mem.rs"),
        "prompt": (
            "Write a clean `no_std` Rust Virtual Address Descriptor (VAD) tracker `src/kernel/nt_mem.rs` (core only). "
            "Define `pub const PAGE_READONLY: u32 = 0x02`, `pub const PAGE_READWRITE: u32 = 0x04`, `pub const PAGE_EXECUTE_READ: u32 = 0x20`, `pub const PAGE_EXECUTE_READWRITE: u32 = 0x40`, "
            "`#[derive(Copy, Clone)] pub struct VadRegion { pub base: u64, pub size: u64, pub protect: u32, pub in_use: bool }`, "
            "`pub struct VadTable { pub regions: [VadRegion; 32] }` with `pub const fn new()`, `pub fn insert(&mut self, base: u64, size: u64, protect: u32) -> bool`, `pub fn remove(&mut self, base: u64) -> bool`, and `pub fn total_bytes(&self) -> u64`. "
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
    report = {"model": MODEL, "milestone": "faz5_10module_nt_sprint", "tasks": []}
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
    with open(os.path.join("workers", "faz5_report.json"), "w", encoding="utf-8") as f:
        json.dump(report, f, indent=2, ensure_ascii=False)
    print(f"ALL 10 DONE in {report['total_elapsed_sec']}s", flush=True)


if __name__ == "__main__":
    main()

