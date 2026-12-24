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
    "Use core:: only. Keep every file concise (25-60 lines), clean, idiomatic, and guaranteed to compile in Rust 2021 no_std."
)

TASKS = [
    (
        "tcp.rs",
        "Write a Rust no_std TCP header & state machine module: "
        "pub const TCP_FIN: u8 = 0x01; pub const TCP_SYN: u8 = 0x02; pub const TCP_RST: u8 = 0x04; pub const TCP_ACK: u8 = 0x10; "
        "#[derive(Copy, Clone, PartialEq, Eq)] pub enum TcpState { Closed, Listen, SynSent, Established, FinWait } "
        "#[derive(Copy, Clone)] pub struct TcpHeader { pub src_port: u16, pub dst_port: u16, pub seq: u32, pub ack: u32, pub flags: u8 }. "
        "Implement pub fn parse_tcp(buf: &[u8]) -> Option<TcpHeader> (requires buf.len() >= 20, big-endian fields, flags at buf[13])."
    ),
    (
        "dns.rs",
        "Write a Rust no_std DNS packet header helper: "
        "#[derive(Copy, Clone)] pub struct DnsHeader { pub id: u16, pub flags: u16, pub qdcount: u16, pub ancount: u16 }. "
        "Implement pub fn parse_dns_header(buf: &[u8]) -> Option<DnsHeader> (requires buf.len() >= 12, big-endian) "
        "and pub fn is_response(&self) -> bool ((self.flags & 0x8000) != 0)."
    ),
    (
        "dhcp.rs",
        "Write a Rust no_std DHCP constants & state helper: "
        "pub const DHCP_DISCOVER: u8 = 1; pub const DHCP_OFFER: u8 = 2; pub const DHCP_REQUEST: u8 = 3; pub const DHCP_ACK: u8 = 5; "
        "pub const DHCP_MAGIC_COOKIE: u32 = 0x6382_5363; "
        "#[derive(Copy, Clone)] pub struct DhcpLease { pub ip: [u8; 4], pub mask: [u8; 4], pub gateway: [u8; 4], pub active: bool }. "
        "Implement pub const fn empty() -> Self and pub const fn from_static(ip: [u8; 4], gw: [u8; 4]) -> Self."
    ),
    (
        "audio_hda.rs",
        "Write a Rust no_std Intel HD Audio (HDA) controller register definitions & volume helper: "
        "pub const HDA_CLASS: u8 = 0x04; pub const HDA_SUBCLASS: u8 = 0x03; pub const HDA_REG_GCAP: usize = 0x00; pub const HDA_REG_GCTL: usize = 0x08; "
        "pub struct AudioMixer { pub master_vol: u8, pub muted: bool }. "
        "Implement pub const fn new() -> Self (vol=75, muted=false), pub fn set_volume(&mut self, v: u8) (clamp 0..=100), pub fn toggle_mute(&mut self)."
    ),
    (
        "usb_xhci.rs",
        "Write a Rust no_std USB 3.0 xHCI controller descriptor & PCI matcher: "
        "pub const XHCI_CLASS: u8 = 0x0C; pub const XHCI_SUBCLASS: u8 = 0x03; pub const XHCI_PROGIF: u8 = 0x30; "
        "pub const fn is_xhci(class: u8, subclass: u8, progif: u8) -> bool. "
        "#[derive(Copy, Clone)] pub struct UsbDeviceDesc { pub vendor_id: u16, pub product_id: u16, pub class: u8, pub addr: u8 }. "
        "Implement pub const fn empty() -> Self."
    ),
    (
        "nvme.rs",
        "Write a Rust no_std NVMe PCIe storage controller descriptor: "
        "pub const NVME_CLASS: u8 = 0x01; pub const NVME_SUBCLASS: u8 = 0x08; pub const NVME_PROGIF: u8 = 0x02; "
        "pub const fn is_nvme(class: u8, subclass: u8, progif: u8) -> bool. "
        "#[derive(Copy, Clone)] pub struct NvmeQueue { pub sq_tail: u16, pub cq_head: u16, pub depth: u16 }. "
        "Implement pub const fn new(depth: u16) -> Self and pub fn next_tail(&mut self) -> u16."
    ),
    (
        "nt_mutex.rs",
        "Write a Rust no_std Windows NT Mutant/Mutex kernel object: "
        "pub struct NtMutex { pub owner_tid: u32, pub count: u32 }. "
        "Implement pub const fn new() -> Self, pub fn try_acquire(&mut self, tid: u32) -> bool (re-entrant for same tid), "
        "pub fn release(&mut self, tid: u32) -> bool, pub fn is_locked(&self) -> bool."
    ),
    (
        "nt_semaphore.rs",
        "Write a Rust no_std Windows NT Semaphore kernel object: "
        "pub struct NtSemaphore { pub count: i32, pub max_count: i32 }. "
        "Implement pub const fn new(initial: i32, max_count: i32) -> Self, "
        "pub fn try_wait(&mut self) -> bool, pub fn release(&mut self, delta: i32) -> bool."
    ),
    (
        "nt_atom.rs",
        "Write a Rust no_std Windows Atom Table (used by RegisterClassA/W): "
        "#[derive(Copy, Clone)] pub struct AtomEntry { pub used: bool, pub id: u16, pub hash: u32 }. "
        "pub struct AtomTable { entries: [AtomEntry; 16], next_id: u16 }. "
        "Implement pub const fn new() -> Self (next_id=0xC000), pub fn add_atom(&mut self, name: &str) -> u16 (FNV-1a hash, deduplicate), "
        "pub fn find_atom(&self, name: &str) -> Option<u16>."
    ),
    (
        "nt_locale.rs",
        "Write a Rust no_std Windows Locale & CodePage constants: "
        "pub const LOCALE_EN_US: u32 = 0x0409; pub const LOCALE_TR_TR: u32 = 0x041F; "
        "pub const CP_UTF8: u32 = 65001; pub const CP_ACP: u32 = 0; "
        "pub fn locale_name(lcid: u32) -> &'static str (0x0409=>'en-US', 0x041F=>'tr-TR', _=>'und')."
    ),
    (
        "nt_path.rs",
        "Write a Rust no_std Windows path parser helpers: "
        "pub fn drive_letter(path: &str) -> Option<u8> (e.g. 'C:\\Windows' -> Some(b'C')), "
        "pub fn is_absolute_win_path(path: &str) -> bool, "
        "pub fn file_ext(path: &str) -> Option<&str> (returns slice after last '.', None if no dot)."
    ),
    (
        "nt_version.rs",
        "Write a Rust no_std Windows OSVERSIONINFOEXW metadata struct: "
        "#[derive(Copy, Clone)] pub struct OsVersionInfo { pub major: u32, pub minor: u32, pub build: u32, pub platform_id: u32 }. "
        "Implement pub const fn aurora_nt_compat() -> Self (major=10, minor=0, build=22631, platform_id=2) "
        "and pub const fn is_win10_or_newer(&self) -> bool."
    ),
    (
        "nt_acl.rs",
        "Write a Rust no_std Windows NT Access Control Entry (ACE) checker: "
        "pub const GENERIC_READ: u32 = 0x8000_0000; pub const GENERIC_WRITE: u32 = 0x4000_0000; pub const GENERIC_EXECUTE: u32 = 0x2000_0000; "
        "#[derive(Copy, Clone)] pub struct AccessCheck { pub granted: u32 }. "
        "Implement pub const fn new(granted: u32) -> Self and pub const fn allows(&self, desired: u32) -> bool."
    ),
    (
        "nt_profile.rs",
        "Write a Rust no_std Kernel performance counter & tick profiler: "
        "pub struct PerfCounter { pub samples: u64, pub min_cycles: u64, pub max_cycles: u64, pub total_cycles: u64 }. "
        "Implement pub const fn new() -> Self, pub fn record(&mut self, cycles: u64), pub fn avg_cycles(&self) -> u64."
    ),
    (
        "win32_user_ext.rs",
        "Write a Rust no_std Win32 user32.dll virtual key & system metric constants: "
        "pub const VK_RETURN: u16 = 0x0D; pub const VK_ESCAPE: u16 = 0x1B; pub const VK_SPACE: u16 = 0x20; "
        "pub const VK_LEFT: u16 = 0x25; pub const VK_UP: u16 = 0x26; pub const VK_RIGHT: u16 = 0x27; pub const VK_DOWN: u16 = 0x28; "
        "pub const SM_CXSCREEN: i32 = 0; pub const SM_CYSCREEN: i32 = 1; "
        "pub const fn get_system_metric(index: i32, w: i32, h: i32) -> i32."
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
    print(f"[Qwen Faz 10] Starting 15-module batch on {MODEL}...", flush=True)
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
    print(f"[Qwen Faz 10] ALL 15 MODULES COMPLETE in {time.time()-t0:.2f}s!", flush=True)


if __name__ == "__main__":
    main()

