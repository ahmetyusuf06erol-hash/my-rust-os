import glob
import json
import os
import subprocess
import time
import urllib.request

OLLAMA_URL = "http://127.0.0.1:11434/api/chat"
MODEL = "qwen2.5-coder:14b-instruct-q3_K_M"
ROOT = r"C:\Users\Ahmet\.gemini\antigravity\scratch\my-rust-os"
SUB_DIR = os.path.join(ROOT, "src", "subsystems")

SYS = (
    "You are a senior Rust no_std x86_64 OS engineer. "
    "Return ONLY raw Rust code (no markdown fences, no explanations, no std, no alloc, no inline asm). "
    "Use core:: only. Keep every file short (20-45 lines), simple, and guaranteed to compile in Rust 2021 no_std."
)

TASKS = [
    ("ui_accent_swatches.rs", "Write a Rust no_std 8-color Accent Palette: pub const ACCENTS: [u32; 8] = [0x38BDF8, 0xA855F7, 0x34D399, 0xF43F5E, 0xF59E0B, 0x60A5FA, 0x818CF8, 0x2DD4BF]; pub fn accent_at(i: usize) -> u32 and pub fn accent_name(i: usize) -> &'static str."),
    ("ui_resize_grip.rs", "Write a Rust no_std bottom-right 14x14 window resize grip hit-tester: pub const fn hit_br_grip(wx: i32, wy: i32, ww: i32, wh: i32, mx: i32, my: i32) -> bool."),
    ("ui_toast_queue.rs", "Write a Rust no_std 4-slot Toast Queue: pub struct ToastQueue { codes: [u8; 4], ttls: [u16; 4] } with pub const fn new() -> Self, pub fn push(&mut self, code: u8, ttl: u16), pub fn tick(&mut self), pub fn active_code(&self) -> Option<u8>."),
    ("win32_kernelbase_v2.rs", "Write a Rust no_std Win32 machine arch constants: pub const IMAGE_FILE_MACHINE_AMD64: u16 = 0x8664; pub const IMAGE_FILE_MACHINE_I386: u16 = 0x014C; pub const fn is_64bit_machine(m: u16) -> bool."),
    ("win32_process_env.rs", "Write a Rust no_std Win32 Process StartupInfo flags: pub const STARTF_USESHOWWINDOW: u32 = 1; pub const STARTF_USESIZE: u32 = 2; pub const STARTF_USEPOSITION: u32 = 4; pub const fn has_flag(flags: u32, bit: u32) -> bool."),
    ("ai_working_mem.rs", "Write a Rust no_std 8-slot u64->u64 Agent Working Memory: pub struct AgentMem { keys: [u64; 8], vals: [u64; 8], used: [bool; 8] } with pub const fn new() -> Self, pub fn set(&mut self, k: u64, v: u64) -> bool, pub fn get(&self, k: u64) -> Option<u64>."),
    ("gpu_tonemap_int.rs", "Write a Rust no_std integer HDR tone-mapper: pub const fn tonemap_u16(v: u16) -> u8 (((v as u32 * 255) / (v as u32 + 256)) as u8)."),
    ("gpu_pass_dag.rs", "Write a Rust no_std 8-pass Render Graph bitmask tracker: pub struct PassGraph { done_mask: u8, total: u8 } with pub const fn new(total: u8) -> Self, pub fn mark_done(&mut self, idx: u8), pub fn all_done(&self) -> bool."),
    ("drv_hid_mouse_pkt.rs", "Write a Rust no_std USB HID Boot Mouse 4-byte report decoder: #[derive(Copy, Clone)] pub struct HidMouse { pub buttons: u8, pub dx: i8, pub dy: i8, pub wheel: i8 } and pub fn decode_hid_mouse(buf: &[u8]) -> Option<HidMouse> (requires buf.len() >= 3)."),
    ("net_http_status.rs", "Write a Rust no_std HTTP status phrase lookup: pub fn http_phrase(code: u16) -> &'static str (200=>'OK', 201=>'Created', 400=>'Bad Request', 404=>'Not Found', 500=>'Internal Server Error', _=>'Unknown')."),
]


def strip_fences(t: str) -> str:
    s = t.strip()
    if s.startswith("```"):
        ls = s.splitlines()
        if ls and ls[0].startswith("```"): ls = ls[1:]
        if ls and ls[-1].strip().startswith("```"): ls = ls[:-1]
        s = "\n".join(ls).strip()
    return s + "\n"


def ask_qwen(p: str) -> str:
    payload = json.dumps({
        "model": MODEL, "stream": False,
        "options": {"num_predict": 600, "temperature": 0.12},
        "messages": [{"role": "system", "content": SYS}, {"role": "user", "content": p}],
    }).encode("utf-8")
    req = urllib.request.Request(OLLAMA_URL, data=payload, headers={"Content-Type": "application/json"}, method="POST")
    with urllib.request.urlopen(req, timeout=120) as resp:
        return strip_fences(json.loads(resp.read().decode("utf-8"))["message"]["content"])


def main():
    t0 = time.time()
    print(f"[Qwen 2.2] Generating {len(TASKS)} modules...", flush=True)
    for i, (fn, pr) in enumerate(TASKS, 1):
        code = ask_qwen(pr)
        with open(os.path.join(SUB_DIR, fn), "w", encoding="utf-8") as f:
            f.write(code)
        print(f"  [{i:02d}/{len(TASKS)}] {fn} ({len(code)}B)", flush=True)
    mods = sorted(os.path.splitext(os.path.basename(f))[0] for f in glob.glob(os.path.join(SUB_DIR, "*.rs")) if not f.endswith("mod.rs"))
    with open(os.path.join(SUB_DIR, "mod.rs"), "w", encoding="utf-8") as f:
        f.write("#![allow(warnings)]\n" + "".join(f"pub mod {m};\n" for m in mods))
    print(f"[Qwen 2.2] Done {len(TASKS)} modules (subsystems={len(mods)}) in {time.time()-t0:.1f}s!", flush=True)


if __name__ == "__main__":
    main()

