import json
import os
import re
import time
import urllib.request

OLLAMA_URL = "http://127.0.0.1:11434/api/chat"
MODEL = "qwen2.5-coder:14b-instruct-q3_K_M"

TASKS = [
    {
        "name": "ahci",
        "output": os.path.join("src", "kernel", "ahci.rs"),
        "prompt": (
            "Write a clean `no_std` Rust AHCI SATA definitions module `src/kernel/ahci.rs` (core only). "
            "Define `pub const PCI_CLASS_STORAGE: u8 = 0x01`, `pub const AHCI_SIG_SATA: u32 = 0x0000_0101`, `pub const AHCI_SIG_ATAPI: u32 = 0xEB14_0101`, "
            "`#[repr(C)] pub struct HbaPort { pub clb: u32, pub clbu: u32, pub fb: u32, pub fbu: u32, pub is: u32, pub ie: u32, pub cmd: u32, pub rsv0: u32, pub tfd: u32, pub sig: u32, pub ssts: u32 }`, "
            "and `pub fn count_active_ports(pi_bitmap: u32) -> u32` (counts set bits). "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "ps2_kbd",
        "output": os.path.join("src", "kernel", "ps2_kbd.rs"),
        "prompt": (
            "Write a clean `no_std` Rust PS/2 Scancode Set 1 translator `src/kernel/ps2_kbd.rs` (core only). "
            "Define `pub struct KbdState { pub shift: bool, pub caps: bool }` with `pub const fn new() -> Self`, "
            "`pub fn handle_scancode(&mut self, code: u8) -> Option<u8>` handling Shift press (0x2A/0x36), Shift release (0xAA/0xB6), "
            "Enter (0x1C -> b'\\n'), Backspace (0x0E -> 8), Space (0x39 -> b' '), digits 0x02..=0x0B, and letters (0x10..=0x19, 0x1E..=0x26, 0x2C..=0x32). "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "ps2_mouse",
        "output": os.path.join("src", "kernel", "ps2_mouse.rs"),
        "prompt": (
            "Write a clean `no_std` Rust PS/2 3-byte mouse packet decoder `src/kernel/ps2_mouse.rs` (core only). "
            "Define `#[derive(Copy, Clone)] pub struct MousePacket { pub dx: i16, pub dy: i16, pub left: bool, pub right: bool, pub middle: bool }` "
            "and `pub fn decode_packet(b0: u8, b1: u8, b2: u8) -> Option<MousePacket>` (verify sync bit `(b0 & 0x08) != 0`, sign-extend dx/dy using bits 4 and 5 of b0, invert dy for screen Y). "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "net_e1000",
        "output": os.path.join("src", "kernel", "net_e1000.rs"),
        "prompt": (
            "Write a clean `no_std` Rust Intel PRO/1000 (82540EM) NIC definitions module `src/kernel/net_e1000.rs` (core only). "
            "Define `pub const E1000_VENDOR: u16 = 0x8086`, `pub const E1000_DEV_82540EM: u16 = 0x100E`, "
            "`pub const REG_CTRL: u32 = 0x0000`, `pub const REG_STATUS: u32 = 0x0008`, `pub const REG_RAL: u32 = 0x5400`, `pub const REG_RAH: u32 = 0x5404`, "
            "`#[derive(Copy, Clone)] pub struct MacAddr(pub [u8; 6])`, and `pub fn is_e1000(vendor: u16, device: u16) -> bool`. "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "ipv4",
        "output": os.path.join("src", "kernel", "ipv4.rs"),
        "prompt": (
            "Write a clean `no_std` Rust IPv4 header & checksum module `src/kernel/ipv4.rs` (core only). "
            "Define `#[derive(Copy, Clone, PartialEq, Eq)] pub struct Ipv4Addr(pub [u8; 4])`, "
            "`#[repr(C, packed)] #[derive(Copy, Clone)] pub struct Ipv4Header { pub ver_ihl: u8, pub tos: u8, pub total_len: u16, pub id: u16, pub flags_frag: u16, pub ttl: u8, pub proto: u8, pub checksum: u16, pub src: [u8; 4], pub dst: [u8; 4] }`, "
            "and `pub fn ipv4_checksum(data: &[u8]) -> u16` (standard RFC 1071 16-bit one's complement checksum). "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "nt_thread",
        "output": os.path.join("src", "kernel", "nt_thread.rs"),
        "prompt": (
            "Write a clean `no_std` Rust Win32 Thread Table `src/kernel/nt_thread.rs` (core only). "
            "Define `#[derive(Copy, Clone, PartialEq, Eq)] pub enum ThreadState { Free, Ready, Running, Exited }`, "
            "`#[derive(Copy, Clone)] pub struct ThreadEntry { pub tid: u32, pub pid: u32, pub entry: u64, pub exit_code: u32, pub state: ThreadState }`, "
            "`pub struct ThreadTable { pub threads: [ThreadEntry; 32], pub next_tid: u32 }` with `pub const fn new()`, "
            "`pub fn create_thread(&mut self, pid: u32, entry: u64) -> Option<u32>`, `pub fn exit_thread(&mut self, tid: u32, code: u32) -> bool`, and `pub fn active_count(&self) -> usize`. "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "nt_tls",
        "output": os.path.join("src", "kernel", "nt_tls.rs"),
        "prompt": (
            "Write a clean `no_std` Rust Win32 Thread Local Storage (TLS) module `src/kernel/nt_tls.rs` (core only). "
            "Define `pub const TLS_OUT_OF_INDEXES: u32 = 0xFFFF_FFFF`, "
            "`pub struct TlsTable { used: [bool; 64], values: [u64; 64] }` with `pub const fn new()`, "
            "`pub fn tls_alloc(&mut self) -> u32`, `pub fn tls_set(&mut self, idx: u32, val: u64) -> bool`, `pub fn tls_get(&self, idx: u32) -> u64`, and `pub fn tls_free(&mut self, idx: u32) -> bool`. "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "nt_module",
        "output": os.path.join("src", "kernel", "nt_module.rs"),
        "prompt": (
            "Write a clean `no_std` Rust Loaded Module Table `src/kernel/nt_module.rs` (core only). "
            "Define `#[derive(Copy, Clone)] pub struct ModuleEntry { pub used: bool, pub name: [u8; 24], pub name_len: usize, pub base: u64, pub size: usize }`, "
            "`pub struct ModuleTable { pub mods: [ModuleEntry; 16] }` with `pub const fn new()`, "
            "`pub fn register(&mut self, name: &str, base: u64, size: usize) -> bool`, `pub fn find_base(&self, name: &str) -> Option<u64>` (case-insensitive ASCII), and `pub fn count(&self) -> usize`. "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "nt_clipboard",
        "output": os.path.join("src", "kernel", "nt_clipboard.rs"),
        "prompt": (
            "Write a clean `no_std` Rust Win32 Clipboard buffer `src/kernel/nt_clipboard.rs` (core only). "
            "Define `pub struct Clipboard { buf: [u8; 128], len: usize }` with `pub const fn new()`, "
            "`pub fn set_text(&mut self, text: &str) -> usize`, `pub fn get_text(&self) -> &str`, and `pub fn clear(&mut self)`. "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "nt_ini",
        "output": os.path.join("src", "kernel", "nt_ini.rs"),
        "prompt": (
            "Write a clean `no_std` Rust Windows .INI parser `src/kernel/nt_ini.rs` (core only). "
            "Expose `pub fn get_ini_value<'a>(ini_text: &'a str, target_key: &str) -> Option<&'a str>` "
            "that scans lines, skips empty lines and lines starting with ';' or '[', splits on '=', trims ASCII spaces, and matches `target_key` using `eq_ignore_ascii_case`. "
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
    report = {"model": MODEL, "milestone": "faz7_10module_hw_win32k", "tasks": []}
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
    with open(os.path.join("workers", "faz7_report.json"), "w", encoding="utf-8") as f:
        json.dump(report, f, indent=2, ensure_ascii=False)
    print(f"ALL 10 DONE in {report['total_elapsed_sec']}s", flush=True)


if __name__ == "__main__":
    main()

