import json
import os
import time
import urllib.request

OLLAMA_URL = "http://127.0.0.1:11434/api/chat"
MODEL = "qwen2.5-coder:14b-instruct-q3_K_M"
OUT_DIR = r"C:\Users\Ahmet\.gemini\antigravity\scratch\my-rust-os\src\kernel"

SYS = (
    "You are a Rust no_std x86_64 OS kernel engineer. "
    "Return ONLY raw Rust code (no markdown fences, no explanations, no std imports, no alloc). "
    "Use core:: only. Keep every file concise (25-60 lines), clean, idiomatic, and guaranteed to compile in Rust 2021 no_std. Never use inline asm."
)

TASKS = [
    (
        "nt_section.rs",
        "Write a Rust no_std NT Section Object (CreateFileMapping/MapViewOfFile) table: "
        "#[derive(Copy, Clone)] pub struct SectionObj { pub used: bool, pub id: u32, pub base: u64, pub size: usize, pub writable: bool }. "
        "pub struct SectionTable { items: [SectionObj; 16], next_id: u32 }. "
        "Implement pub const fn new() -> Self, pub fn create(&mut self, base: u64, size: usize, writable: bool) -> Option<u32>, "
        "pub fn get(&self, id: u32) -> Option<SectionObj>, pub fn close(&mut self, id: u32) -> bool."
    ),
    (
        "nt_job.rs",
        "Write a Rust no_std NT Job Object process-group limit struct: "
        "#[derive(Copy, Clone)] pub struct JobObject { pub id: u32, pub active_procs: u32, pub max_procs: u32, pub max_mem_mb: u32 }. "
        "Implement pub const fn new(id: u32, max_procs: u32, max_mem_mb: u32) -> Self, "
        "pub fn assign_process(&mut self) -> bool, pub fn release_process(&mut self)."
    ),
    (
        "nt_io_ring.rs",
        "Write a Rust no_std NT I/O Completion Port (IOCP) ring queue: "
        "#[derive(Copy, Clone)] pub struct IoPacket { pub key: u64, pub bytes: u32, pub status: u32 }. "
        "pub struct IoCompletionQueue { ring: [IoPacket; 16], head: usize, tail: usize, count: usize }. "
        "Implement pub const fn new() -> Self, pub fn post(&mut self, pkt: IoPacket) -> bool, "
        "pub fn poll(&mut self) -> Option<IoPacket>, pub fn len(&self) -> usize."
    ),
    (
        "nt_power.rs",
        "Write a Rust no_std ACPI Power Management state tracker: "
        "#[derive(Copy, Clone, PartialEq, Eq)] pub enum PowerState { S0Working, S3Sleep, S4Hibernate, S5Shutdown }. "
        "pub struct PowerManager { pub state: PowerState, pub ac_online: bool, pub battery_pct: u8 }. "
        "Implement pub const fn new() -> Self, pub fn transition(&mut self, next: PowerState) -> bool, pub fn state_name(&self) -> &'static str."
    ),
    (
        "nt_debug.rs",
        "Write a Rust no_std Kernel Debug Log ring buffer (for OutputDebugStringA): "
        "pub struct DebugLog { buf: [u8; 256], len: usize }. "
        "Implement pub const fn new() -> Self, pub fn append(&mut self, msg: &str), "
        "pub fn as_str(&self) -> &str (using core::str::from_utf8), pub fn clear(&mut self)."
    ),
    (
        "nt_crypto.rs",
        "Write a Rust no_std Xorshift64 PRNG and FNV-1a 64-bit hash helper (for ASLR & CryptGenRandom): "
        "pub struct Rng64 { state: u64 }. "
        "Implement pub const fn new(seed: u64) -> Self (if seed==0 use 0x9E37_79B9_7F4A_7C15), "
        "pub fn next_u64(&mut self) -> u64, and pub fn fnv1a_64(data: &[u8]) -> u64."
    ),
    (
        "nt_symlink.rs",
        "Write a Rust no_std NT Object Manager Symbolic Link table (e.g. C: -> HarddiskVolume1): "
        "#[derive(Copy, Clone)] pub struct Symlink { pub drive: u8, pub vol_id: u32, pub active: bool }. "
        "pub struct SymlinkTable { links: [Symlink; 8] }. "
        "Implement pub const fn new() -> Self, pub fn mount(&mut self, drive: u8, vol_id: u32) -> bool, "
        "pub fn resolve(&self, drive: u8) -> Option<u32>."
    ),
    (
        "nt_wchar.rs",
        "Write a Rust no_std Windows UTF-16LE (LPCWSTR) helper module: "
        "pub fn utf16_len(slice: &[u16]) -> usize (stops at 0 or slice.len()), "
        "pub fn utf16_eq_ascii_ignore_case(w: &[u16], ascii: &str) -> bool, "
        "pub fn ascii_to_utf16(src: &str, dst: &mut [u16]) -> usize."
    ),
    (
        "win32_gdi_ext.rs",
        "Write a Rust no_std Win32 GDI32 object table (Brushes/Pens/Fonts): "
        "#[derive(Copy, Clone, PartialEq, Eq)] pub enum GdiKind { Brush, Pen, Font }. "
        "#[derive(Copy, Clone)] pub struct GdiObj { pub used: bool, pub handle: u32, pub kind: GdiKind, pub color: u32 }. "
        "pub struct GdiTable { objs: [GdiObj; 16], next_h: u32 }. "
        "Implement pub const fn new() -> Self, pub fn create_solid_brush(&mut self, color: u32) -> u32, "
        "pub fn get_color(&self, handle: u32) -> Option<u32>, pub fn delete_object(&mut self, handle: u32) -> bool."
    ),
    (
        "win32_msvcrt.rs",
        "Write a Rust no_std minimal C-runtime (msvcrt.dll) pure-slice helpers: "
        "pub fn c_strlen(buf: &[u8]) -> usize (until 0 byte or len), "
        "pub fn c_atoi(s: &[u8]) -> i32 (handles optional '-' and ASCII digits), "
        "pub fn c_memcmp(a: &[u8], b: &[u8], n: usize) -> i32."
    ),
    (
        "net_icmp.rs",
        "Write a Rust no_std ICMP (Ping) header parser: "
        "pub const ICMP_ECHO_REPLY: u8 = 0; pub const ICMP_ECHO_REQUEST: u8 = 8; "
        "#[derive(Copy, Clone)] pub struct IcmpHeader { pub icmp_type: u8, pub code: u8, pub checksum: u16, pub id: u16, pub seq: u16 }. "
        "Implement pub fn parse_icmp(buf: &[u8]) -> Option<IcmpHeader> (requires buf.len() >= 8, big-endian) and pub fn is_echo_reply(&self) -> bool."
    ),
    (
        "net_socket.rs",
        "Write a Rust no_std Winsock2 (ws2_32.dll) socket table: "
        "#[derive(Copy, Clone, PartialEq, Eq)] pub enum SockProto { Tcp, Udp }. "
        "#[derive(Copy, Clone)] pub struct SocketEntry { pub used: bool, pub fd: u32, pub proto: SockProto, pub port: u16 }. "
        "pub struct SocketTable { socks: [SocketEntry; 16], next_fd: u32 }. "
        "Implement pub const fn new() -> Self, pub fn socket(&mut self, proto: SockProto) -> u32, "
        "pub fn bind(&mut self, fd: u32, port: u16) -> bool, pub fn close(&mut self, fd: u32) -> bool."
    ),
    (
        "gpu_virtio.rs",
        "Write a Rust no_std Virtual GPU PCI matcher & display mode helper: "
        "pub const fn is_bochs_vga(vendor: u16, device: u16) -> bool (0x1234:0x1111 or 0x80EE:0xBEEF), "
        "pub const fn is_virtio_gpu(vendor: u16, device: u16) -> bool (0x1AF4:0x1050), "
        "#[derive(Copy, Clone)] pub struct DisplayMode { pub width: u32, pub height: u32, pub bpp: u8 }. "
        "Implement pub const fn framebuffer_bytes(&self) -> usize."
    ),
    (
        "fs_cache.rs",
        "Write a Rust no_std 8-slot disk sector cache metadata table: "
        "#[derive(Copy, Clone)] pub struct CacheSlot { pub valid: bool, pub lba: u64, pub age: u32, pub tag: u32 }. "
        "pub struct SectorCache { slots: [CacheSlot; 8], tick: u32 }. "
        "Implement pub const fn new() -> Self, pub fn lookup(&mut self, lba: u64) -> Option<usize>, "
        "pub fn insert(&mut self, lba: u64, tag: u32) -> usize, pub fn invalidate(&mut self, lba: u64)."
    ),
    (
        "ui_blur.rs",
        "Write a Rust no_std fast 3-tap horizontal RGB box blur helper (0x00RRGGBB pixels): "
        "pub fn avg3_rgb(a: u32, b: u32, c: u32) -> u32 (averages R, G, B channels cleanly using u32 math), "
        "and pub fn blur_row_in_place(row: &mut [u32]) (safely handles len < 3 without panicking)."
    ),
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


def main():
    t0 = time.time()
    print(f"[Qwen Faz 11] Starting 15-module batch on {MODEL}...", flush=True)
    for idx, (fname, prompt) in enumerate(TASKS, 1):
        ts = time.time()
        payload = json.dumps({
            "model": MODEL,
            "stream": False,
            "options": {"num_predict": 700, "temperature": 0.15},
            "messages": [
                {"role": "system", "content": SYS},
                {"role": "user", "content": prompt},
            ],
        }).encode("utf-8")
        req = urllib.request.Request(
            OLLAMA_URL,
            data=payload,
            headers={"Content-Type": "application/json"},
            method="POST",
        )
        with urllib.request.urlopen(req, timeout=120) as resp:
            data = json.loads(resp.read().decode("utf-8"))
        code = strip_fences(data["message"]["content"])
        out_path = os.path.join(OUT_DIR, fname)
        with open(out_path, "w", encoding="utf-8") as f:
            f.write(code)
        print(f"  [{idx:02d}/15] {fname} ({len(code)} bytes) in {time.time()-ts:.2f}s", flush=True)
    print(f"[Qwen Faz 11] ALL 15 MODULES COMPLETE in {time.time()-t0:.2f}s!", flush=True)


if __name__ == "__main__":
    main()

