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
    "Use core:: only. Keep every file concise (25-55 lines), clean, and guaranteed to compile in Rust 2021 no_std."
)

TASKS = [
    ("nt_wait.rs", "Write a Rust no_std Win32 WaitForSingleObject/WaitForMultipleObjects state helper: pub const WAIT_OBJECT_0: u32 = 0; pub const WAIT_TIMEOUT: u32 = 0x102; pub const WAIT_FAILED: u32 = 0xFFFF_FFFF; pub fn check_wait_any(signals: &[bool]) -> u32 (returns index if any true, else WAIT_TIMEOUT) and pub fn check_wait_all(signals: &[bool]) -> u32."),
    ("nt_critsec.rs", "Write a Rust no_std Win32 CRITICAL_SECTION struct: pub struct CriticalSection { pub owner_tid: u32, pub recursion: u32 } with pub const fn new() -> Self, pub fn enter(&mut self, tid: u32) -> bool, pub fn leave(&mut self, tid: u32) -> bool."),
    ("nt_fiber.rs", "Write a Rust no_std Win32 Fiber context struct: #[derive(Copy, Clone)] pub struct Fiber { pub id: u32, pub rsp: u64, pub rip: u64, pub active: bool } and pub struct FiberTable { items: [Fiber; 8] } with pub const fn new() -> Self, pub fn create(&mut self, rip: u64, rsp: u64) -> Option<u32>."),
    ("nt_srwlock.rs", "Write a Rust no_std Win32 Slim Reader/Writer Lock (SRWLOCK): pub struct SrwLock { readers: u32, writer: bool } with pub const fn new() -> Self, pub fn try_read(&mut self) -> bool, pub fn release_read(&mut self), pub fn try_write(&mut self) -> bool, pub fn release_write(&mut self)."),
    ("nt_condvar.rs", "Write a Rust no_std Win32 CONDITION_VARIABLE counter: pub struct CondVar { waiters: u32, seq: u64 } with pub const fn new() -> Self, pub fn wake_one(&mut self) -> bool, pub fn wake_all(&mut self) -> u32, pub fn add_waiter(&mut self)."),
    ("nt_apc.rs", "Write a Rust no_std NT Asynchronous Procedure Call (APC) queue: #[derive(Copy, Clone)] pub struct ApcEntry { pub used: bool, pub func_addr: u64, pub arg: u64 } pub struct ApcQueue { items: [ApcEntry; 8] } with pub const fn new() -> Self, pub fn enqueue(&mut self, func_addr: u64, arg: u64) -> bool, pub fn dequeue(&mut self) -> Option<ApcEntry>."),
    ("nt_dpc.rs", "Write a Rust no_std NT Deferred Procedure Call (DPC) queue: #[derive(Copy, Clone)] pub struct DpcItem { pub used: bool, pub priority: u8, pub handler: u64 } pub struct DpcQueue { items: [DpcItem; 8] } with pub const fn new() -> Self, pub fn insert(&mut self, priority: u8, handler: u64) -> bool, pub fn pop_highest(&mut self) -> Option<DpcItem>."),
    ("nt_pool.rs", "Write a Rust no_std NT Kernel Tagged Pool (ExAllocatePoolWithTag) tracker: #[derive(Copy, Clone)] pub struct PoolEntry { pub used: bool, pub tag: u32, pub size: usize } pub struct PoolTracker { entries: [PoolEntry; 16] } with pub const fn new() -> Self, pub fn record_alloc(&mut self, tag: u32, size: usize) -> bool, pub fn total_bytes(&self) -> usize."),
    ("nt_irp.rs", "Write a Rust no_std NT I/O Request Packet (IRP) struct: pub const IRP_MJ_CREATE: u8 = 0; pub const IRP_MJ_READ: u8 = 3; pub const IRP_MJ_WRITE: u8 = 4; #[derive(Copy, Clone)] pub struct Irp { pub major: u8, pub status: u32, pub info: usize, pub completed: bool } with pub const fn new(major: u8) -> Self and pub fn complete(&mut self, status: u32, info: usize)."),
    ("nt_driver.rs", "Write a Rust no_std NT Driver Object registry: #[derive(Copy, Clone)] pub struct DriverObj { pub used: bool, pub id: u32, pub base: u64 } pub struct DriverRegistry { drivers: [DriverObj; 16] } with pub const fn new() -> Self, pub fn register(&mut self, id: u32, base: u64) -> bool, pub fn count(&self) -> usize."),
    ("nt_device.rs", "Write a Rust no_std NT Device Object table: #[derive(Copy, Clone, PartialEq, Eq)] pub enum DevType { Disk, Network, Display, Keyboard, Mouse } #[derive(Copy, Clone)] pub struct DeviceObj { pub used: bool, pub id: u32, pub kind: DevType } pub struct DeviceTable { devs: [DeviceObj; 16] } with pub const fn new() -> Self, pub fn attach(&mut self, id: u32, kind: DevType) -> bool."),
    ("nt_exception.rs", "Write a Rust no_std Windows SEH (Structured Exception Handling) constants & code name helper: pub const STATUS_ACCESS_VIOLATION: u32 = 0xC000_0005; pub const STATUS_ILLEGAL_INSTRUCTION: u32 = 0xC000_001D; pub const STATUS_INTEGER_DIVIDE_BY_ZERO: u32 = 0xC000_0094; pub const STATUS_STACK_OVERFLOW: u32 = 0xC000_00FD; pub fn seh_name(code: u32) -> &'static str."),
    ("nt_pe_tls.rs", "Write a Rust no_std PE64 TLS Directory parser (IMAGE_TLS_DIRECTORY64): #[derive(Copy, Clone)] pub struct PeTlsDir { pub start_va: u64, pub end_va: u64, pub index_va: u64, pub callbacks_va: u64 } and pub fn parse_tls64(buf: &[u8]) -> Option<PeTlsDir> (requires buf.len() >= 32, little-endian u64s)."),
    ("nt_pe_res.rs", "Write a Rust no_std PE Resource Directory header parser: #[derive(Copy, Clone)] pub struct ResDirHeader { pub named_entries: u16, pub id_entries: u16 } and pub fn parse_res_dir(buf: &[u8]) -> Option<ResDirHeader> (requires buf.len() >= 16, u16 at 12..14 and 14..16)."),
    ("win32_com.rs", "Write a Rust no_std COM/HRESULT helper: pub const S_OK: i32 = 0; pub const S_FALSE: i32 = 1; pub const E_NOTIMPL: i32 = -2147467263; pub const E_FAIL: i32 = -2147467259; pub const fn succeeded(hr: i32) -> bool (hr >= 0) and pub const fn failed(hr: i32) -> bool (hr < 0)."),
    ("win32_shell.rs", "Write a Rust no_std Shell32 Execute verb classifier: #[derive(Copy, Clone, PartialEq, Eq)] pub enum ShellVerb { Open, Edit, RunAs, Print, Unknown } and pub fn parse_verb(s: &str) -> ShellVerb (case-insensitive using eq_ignore_ascii_case)."),
    ("win32_dialog.rs", "Write a Rust no_std Win32 Dialog box button constants & result helper: pub const MB_OK: u32 = 0; pub const MB_OKCANCEL: u32 = 1; pub const MB_YESNO: u32 = 4; pub const IDOK: i32 = 1; pub const IDCANCEL: i32 = 2; pub const IDYES: i32 = 6; pub const IDNO: i32 = 7; pub const fn default_button_result(flags: u32) -> i32."),
    ("win32_d3d.rs", "Write a Rust no_std Direct3D/DXGI pixel format & swapchain descriptor: #[derive(Copy, Clone, PartialEq, Eq)] pub enum DxgiFormat { B8G8R8A8Unorm, R8G8B8A8Unorm, R16G16B16A16Float } #[derive(Copy, Clone)] pub struct SwapChainDesc { pub width: u32, pub height: u32, pub buffers: u32, pub format: DxgiFormat } with pub const fn bytes_per_pixel(f: DxgiFormat) -> usize."),
    ("win32_xinput.rs", "Write a Rust no_std XInput Gamepad state struct: pub const XINPUT_GAMEPAD_A: u16 = 0x1000; pub const XINPUT_GAMEPAD_B: u16 = 0x2000; pub const XINPUT_GAMEPAD_START: u16 = 0x0010; #[derive(Copy, Clone)] pub struct GamepadState { pub buttons: u16, pub lx: i16, pub ly: i16 } with pub const fn empty() -> Self and pub const fn is_pressed(&self, mask: u16) -> bool."),
    ("win32_audio.rs", "Write a Rust no_std WASAPI PCM audio format descriptor: #[derive(Copy, Clone)] pub struct WaveFormat { pub channels: u16, pub sample_rate: u32, pub bits_per_sample: u16 } with pub const fn cd_stereo() -> Self (2, 44100, 16) and pub const fn byte_rate(&self) -> u32."),
    ("net_http.rs", "Write a Rust no_std minimal HTTP/1.1 request line parser: #[derive(Copy, Clone, PartialEq, Eq)] pub enum HttpMethod { Get, Post, Head, Other } pub fn parse_method(req: &[u8]) -> HttpMethod (checks b'GET ', b'POST ', b'HEAD ')."),
    ("net_tls_rec.rs", "Write a Rust no_std TLS 1.3 record layer header parser: pub const TLS_HANDSHAKE: u8 = 22; pub const TLS_APP_DATA: u8 = 23; #[derive(Copy, Clone)] pub struct TlsRecordHdr { pub content_type: u8, pub version: u16, pub length: u16 } and pub fn parse_tls_record(buf: &[u8]) -> Option<TlsRecordHdr> (requires buf.len() >= 5)."),
    ("hw_smbios.rs", "Write a Rust no_std SMBIOS 3.0 entry point header validator: pub fn is_smbios3_anchor(buf: &[u8]) -> bool (checks buf.len() >= 5 && &buf[0..5] == b'_SM3_') and pub fn is_smbios2_anchor(buf: &[u8]) -> bool (checks &buf[0..4] == b'_SM_')."),
    ("hw_msr.rs", "Write a Rust no_std x86_64 MSR address constants (NO inline asm): pub const IA32_APIC_BASE: u32 = 0x1B; pub const IA32_EFER: u32 = 0xC000_0080; pub const IA32_STAR: u32 = 0xC000_0081; pub const IA32_LSTAR: u32 = 0xC000_0082; pub const IA32_FS_BASE: u32 = 0xC000_0100; pub const IA32_GS_BASE: u32 = 0xC000_0101; pub fn msr_name(msr: u32) -> &'static str."),
    ("hw_cpuid_feat.rs", "Write a Rust no_std CPUID feature flag decoder: #[derive(Copy, Clone)] pub struct CpuFeatures { pub sse: bool, pub sse2: bool, pub avx: bool, pub apic: bool, pub x2apic: bool } and pub const fn decode_cpuid1(ecx: u32, edx: u32) -> CpuFeatures (edx bit 9=apic, 25=sse, 26=sse2; ecx bit 21=x2apic, 28=avx)."),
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
    print(f"[Qwen Factory] Generating {len(TASKS)} modules on local {MODEL}...", flush=True)
    for idx, (fname, prompt) in enumerate(TASKS, 1):
        ts = time.time()
        code = ask_qwen(prompt)
        with open(os.path.join(KERNEL_DIR, fname), "w", encoding="utf-8") as f:
            f.write(code)
        print(f"  [{idx:02d}/{len(TASKS)}] {fname} ({len(code)}B) in {time.time()-ts:.2f}s", flush=True)

    total_mods = rebuild_mod_rs()
    print(f"[Qwen Factory] Registered {total_mods} modules in mod.rs. Running cargo build...", flush=True)

    for attempt in range(1, 5):
        res = subprocess.run(
            ["cargo", "build", "--release", "--target", "x86_64-unknown-uefi"],
            cwd=ROOT, capture_output=True, text=True
        )
        if res.returncode == 0:
            print(f"[Qwen Factory] BUILD PASSED (0 errors, {total_mods} modules) on attempt {attempt}!", flush=True)
            vdi = subprocess.run(["python", "make_disk.py"], cwd=ROOT, capture_output=True, text=True)
            print(vdi.stdout.strip(), flush=True)
            print(f"[Qwen Factory] ALL DONE in {time.time()-t0:.2f}s!", flush=True)
            return

        # Parse failing src\kernel\*.rs files and let Qwen self-fix them locally!
        err_text = res.stderr
        bad_files = set()
        for line in err_text.splitlines():
            if "src\\kernel\\" in line:
                part = line.split("src\\kernel\\")[1].split(":")[0].strip()
                if part.endswith(".rs"):
                    bad_files.add(part)
        print(f"[Qwen Factory] Attempt {attempt} failed in {sorted(bad_files)}. Asking Qwen to self-fix...", flush=True)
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

    print("[Qwen Factory] Build still has errors after 4 self-fix rounds.", flush=True)


if __name__ == "__main__":
    main()

