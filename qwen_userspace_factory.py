import glob
import json
import os
import subprocess
import time
import urllib.request

OLLAMA_URL = "http://127.0.0.1:11434/api/chat"
MODEL = "qwen2.5-coder:14b-instruct-q3_K_M"
ROOT = r"C:\Users\Ahmet\.gemini\antigravity\scratch\my-rust-os"
USER_DIR = os.path.join(ROOT, "src", "userspace")
MAIN_RS = os.path.join(ROOT, "src", "main.rs")

SYS = (
    "You are a Rust no_std x86_64 OS userspace & desktop application engineer. "
    "Return ONLY raw Rust code (no markdown fences, no explanations, no std, no alloc, no inline asm). "
    "Use core:: only. Keep every file concise (25-55 lines), clean, and guaranteed to compile in Rust 2021 no_std."
)

TASKS = [
    ("app_launcher.rs", "Write a Rust no_std Spotlight/Start App Launcher registry: #[derive(Copy, Clone)] pub struct AppMeta { pub id: u8, pub name: &'static str, pub category: &'static str } pub const APPS: [AppMeta; 6] (Terminal, Files, TaskMgr, Settings, Notes, Calc). Implement pub fn find_app_by_prefix(q: &str) -> Option<AppMeta>."),
    ("app_terminal.rs", "Write a Rust no_std Userspace Shell Command Parser: #[derive(Copy, Clone, PartialEq, Eq)] pub enum ShellCmd { Help, Clear, Ver, Ls, Run, Theme, Calc, Unknown } and pub fn parse_shell_cmd(line: &str) -> ShellCmd."),
    ("app_files.rs", "Write a Rust no_std File Manager UI state: pub struct FileManager { pub selected: usize, pub count: usize, pub show_hidden: bool } with pub const fn new(count: usize) -> Self, pub fn move_up(&mut self), pub fn move_down(&mut self), pub fn toggle_hidden(&mut self)."),
    ("app_taskmgr.rs", "Write a Rust no_std Task Manager model: #[derive(Copy, Clone)] pub struct TaskRow { pub active: bool, pub pid: u32, pub cpu_pct: u8, pub mem_kb: u32 } pub struct TaskManager { pub rows: [TaskRow; 8] } with pub const fn new() -> Self, pub fn add_task(&mut self, pid: u32, cpu_pct: u8, mem_kb: u32) -> bool, pub fn kill_pid(&mut self, pid: u32) -> bool, pub fn total_mem_kb(&self) -> u32."),
    ("app_settings.rs", "Write a Rust no_std System Settings state: pub struct SystemSettings { pub theme_idx: u8, pub volume: u8, pub brightness: u8, pub aero_snap: bool, pub glass_blur: bool } with pub const fn defaults() -> Self, pub fn cycle_theme(&mut self), pub fn set_volume(&mut self, v: u8)."),
    ("app_notepad.rs", "Write a Rust no_std Notepad text buffer: pub struct Notepad { buf: [u8; 256], len: usize, pub dirty: bool } with pub const fn new() -> Self, pub fn insert_byte(&mut self, b: u8), pub fn backspace(&mut self), pub fn text(&self) -> &str, pub fn mark_saved(&mut self)."),
    ("app_calc.rs", "Write a Rust no_std Desktop Calculator engine: #[derive(Copy, Clone, PartialEq, Eq)] pub enum CalcOp { None, Add, Sub, Mul, Div } pub struct Calculator { pub acc: i64, pub cur: i64, pub op: CalcOp } with pub const fn new() -> Self, pub fn push_digit(&mut self, d: u8), pub fn set_op(&mut self, op: CalcOp), pub fn eval(&mut self) -> i64, pub fn clear(&mut self)."),
    ("app_clock.rs", "Write a Rust no_std Stopwatch & Timer state: pub struct Stopwatch { pub running: bool, pub elapsed_ms: u64 } with pub const fn new() -> Self, pub fn toggle(&mut self), pub fn tick(&mut self, dt_ms: u64), pub fn reset(&mut self)."),
    ("app_sysinfo.rs", "Write a Rust no_std About AuroraOS metadata struct: pub struct AboutInfo { pub os_name: &'static str, pub version: &'static str, pub arch: &'static str, pub kernel_modules: u16 } and pub const fn aurora_about() -> AboutInfo (AuroraOS, 1.3, x86_64, 162)."),
    ("app_win32_runner.rs", "Write a Rust no_std Win32/Win64 App Launch History tracker: #[derive(Copy, Clone)] pub struct LaunchRecord { pub used: bool, pub is_64bit: bool, pub exit_code: u32 } pub struct Win32RunnerLog { records: [LaunchRecord; 8], count: usize } with pub const fn new() -> Self, pub fn record(&mut self, is_64bit: bool, exit_code: u32), pub fn total_launched(&self) -> usize."),
    ("svc_session.rs", "Write a Rust no_std User Session & Lock Screen manager: #[derive(Copy, Clone, PartialEq, Eq)] pub enum SessionState { Locked, Active, Switching } pub struct SessionSvc { pub state: SessionState, pub uid: u32 } with pub const fn new() -> Self, pub fn lock(&mut self), pub fn unlock(&mut self, uid: u32)."),
    ("svc_audio.rs", "Write a Rust no_std Userspace Audio Mixer service: pub struct AudioSvc { pub master: u8, pub muted: bool, pub app_vols: [u8; 4] } with pub const fn new() -> Self, pub fn effective_vol(&self, app_idx: usize) -> u8."),
    ("svc_network.rs", "Write a Rust no_std Network Manager service: #[derive(Copy, Clone, PartialEq, Eq)] pub enum NetLink { Down, Ethernet, Wifi } pub struct NetSvc { pub link: NetLink, pub ipv4: [u8; 4], pub dns: [u8; 4] } with pub const fn offline() -> Self, pub fn connect_eth(&mut self, ip: [u8; 4], dns: [u8; 4])."),
    ("svc_power.rs", "Write a Rust no_std Power Daemon service: pub struct PowerSvc { pub idle_secs: u32, pub sleep_after_secs: u32, pub screen_dim: bool } with pub const fn new() -> Self, pub fn tick_sec(&mut self), pub fn user_activity(&mut self)."),
    ("svc_notify.rs", "Write a Rust no_std Notification Center history: #[derive(Copy, Clone)] pub struct NotifItem { pub used: bool, pub app_id: u8, pub code: u16 } pub struct NotifCenter { items: [NotifItem; 8], unread: usize } with pub const fn new() -> Self, pub fn push(&mut self, app_id: u8, code: u16), pub fn clear_unread(&mut self), pub fn unread_count(&self) -> usize."),
    ("svc_clipboard.rs", "Write a Rust no_std Clipboard History ring (4 slots of 32 bytes): pub struct ClipHistory { slots: [[u8; 32]; 4], lens: [usize; 4], head: usize } with pub const fn new() -> Self, pub fn push(&mut self, s: &str), pub fn latest(&self) -> &str."),
    ("svc_pkg.rs", "Write a Rust no_std Package & App Registry: #[derive(Copy, Clone)] pub struct PkgEntry { pub installed: bool, pub id: u32, pub version: u16 } pub struct PkgDb { pkgs: [PkgEntry; 16] } with pub const fn new() -> Self, pub fn install(&mut self, id: u32, version: u16) -> bool, pub fn is_installed(&self, id: u32) -> bool."),
    ("svc_shortcut.rs", "Write a Rust no_std Global Shortcut Action enum: #[derive(Copy, Clone, PartialEq, Eq)] pub enum ShortcutAction { None, Spotlight, SwitchWindow, TaskManager, LockScreen, ToggleTheme } and pub const fn resolve_shortcut(ctrl: bool, alt: bool, shift: bool, key: u8) -> ShortcutAction."),
    ("svc_theme_engine.rs", "Write a Rust no_std Dynamic Glass Opacity & Accent Engine: pub struct ThemeEngine { pub accent: u32, pub glass_alpha: u8, pub dark: bool } with pub const fn glass_default() -> Self, pub fn set_accent(&mut self, rgb: u32), pub fn set_glass_alpha(&mut self, a: u8)."),
    ("svc_telemetry.rs", "Write a Rust no_std 32-sample CPU/RAM Sparkline ring buffer: pub struct TelemetryRing { cpu: [u8; 32], mem: [u8; 32], idx: usize } with pub const fn new() -> Self, pub fn sample(&mut self, cpu_pct: u8, mem_pct: u8), pub fn avg_cpu(&self) -> u8."),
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


def rebuild_userspace_mod() -> int:
    os.makedirs(USER_DIR, exist_ok=True)
    files = sorted(glob.glob(os.path.join(USER_DIR, "*.rs")))
    mods = [os.path.splitext(os.path.basename(f))[0] for f in files if os.path.basename(f) != "mod.rs"]
    content = "".join(f"#[allow(dead_code)]\npub mod {m};\n" for m in mods)
    with open(os.path.join(USER_DIR, "mod.rs"), "w", encoding="utf-8") as f:
        f.write(content)
    with open(MAIN_RS, "r", encoding="utf-8") as f:
        main_src = f.read()
    if "mod userspace;" not in main_src:
        main_src = main_src.replace("mod kernel;", "mod kernel;\nmod userspace;", 1)
        with open(MAIN_RS, "w", encoding="utf-8") as f:
            f.write(main_src)
    return len(mods)


def main():
    os.makedirs(USER_DIR, exist_ok=True)
    t0 = time.time()
    print(f"[Qwen Userspace Factory] Generating {len(TASKS)} upper-layer modules on local {MODEL}...", flush=True)
    for idx, (fname, prompt) in enumerate(TASKS, 1):
        ts = time.time()
        code = ask_qwen(prompt)
        with open(os.path.join(USER_DIR, fname), "w", encoding="utf-8") as f:
            f.write(code)
        print(f"  [{idx:02d}/{len(TASKS)}] {fname} ({len(code)}B) in {time.time()-ts:.2f}s", flush=True)

    u_mods = rebuild_userspace_mod()
    print(f"[Qwen Userspace Factory] Registered {u_mods} userspace modules (+162 kernel = {162 + u_mods} total). Compiling...", flush=True)

    for attempt in range(1, 5):
        res = subprocess.run(
            ["cargo", "build", "--release", "--target", "x86_64-unknown-uefi"],
            cwd=ROOT, capture_output=True, text=True
        )
        if res.returncode == 0:
            print(f"[Qwen Userspace Factory] BUILD PASSED (0 errors, {162 + u_mods} total modules) on attempt {attempt}!", flush=True)
            vdi = subprocess.run(["python", "make_disk.py"], cwd=ROOT, capture_output=True, text=True)
            print(vdi.stdout.strip(), flush=True)
            print(f"[Qwen Userspace Factory] ALL DONE in {time.time()-t0:.2f}s!", flush=True)
            return

        err_text = res.stderr
        bad_files = set()
        for line in err_text.splitlines():
            if "src\\userspace\\" in line:
                part = line.split("src\\userspace\\")[1].split(":")[0].strip()
                if part.endswith(".rs"):
                    bad_files.add(part)
        print(f"[Qwen Userspace Factory] Attempt {attempt} failed in {sorted(bad_files)}. Self-fixing locally...", flush=True)
        for bf in sorted(bad_files):
            path = os.path.join(USER_DIR, bf)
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

    print("[Qwen Userspace Factory] Build still has errors after 4 local self-fix rounds.", flush=True)


if __name__ == "__main__":
    main()

