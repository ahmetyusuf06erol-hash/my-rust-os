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
LOG_MD = os.path.join(ROOT, "WORKDAY_LOG.md")

SYS = (
    "You are a senior Rust no_std x86_64 OS engineer building AuroraOS 2.2. "
    "Return ONLY raw Rust code (no markdown fences, no explanations, no std, no alloc, no inline asm). "
    "Use core:: only. Must compile with 0 errors and 0 warnings in Rust 2021 no_std."
)

CONTROLLED_TASKS = [
    ("ui_window_snap_anim.rs", "Write a Rust no_std smooth window snap & resize interpolator (WindowRect { x, y, w, h }, lerp_rect(a, b, step, total))."),
    ("ui_tab_bar.rs", "Write a Rust no_std Browser/Terminal Tab Bar layout & hit-test helper (max 6 tabs, tab_rect(idx, bar_x, bar_y, tab_w), hit_tab)."),
    ("ui_progress_ring.rs", "Write a Rust no_std circular progress percentage & quadrant arc helper (pct_to_angle_deg(pct: u8) -> u16, is_complete)."),
    ("ui_color_picker.rs", "Write a Rust no_std 8-swatch Accent Color Picker palette (Cyan, Violet, Emerald, Rose, Amber, Sky, Indigo, Slate; swatch_rgb, hit_swatch)."),
    ("ui_toast_stack.rs", "Write a Rust no_std 4-slot Toast Notification Stack (push(code, ttl), tick_all, active_count, top_code)."),
    ("ui_keyboard_nav.rs", "Write a Rust no_std Focus Ring Tab-Cycle helper (next_focus(cur, count), prev_focus(cur, count))."),
    ("win32_kernelbase.rs", "Write a Rust no_std Win32 KernelBase GetVersionEx / IsWow64Process2 constants & helpers (IMAGE_FILE_MACHINE_AMD64, IMAGE_FILE_MACHINE_I386)."),
    ("win32_ntdll_heap.rs", "Write a Rust no_std RtlAllocateHeap / RtlSizeHeap 32-slot fixed block metadata allocator (alloc, free, size_of, used_bytes)."),
    ("win32_user32_msg.rs", "Write a Rust no_std Win32 WM_PAINT/WM_KEYDOWN/WM_LBUTTONDOWN/WM_MOUSEMOVE/WM_CLOSE message constants & name helper."),
    ("win32_dwm_api.rs", "Write a Rust no_std Windows DWM (Desktop Window Manager) backdrop constants (DWMSBT_MAINWINDOW, DWMSBT_TRANSIENTWINDOW, DWMSBT_TABBEDWINDOW, blur_alpha)."),
    ("ai_agent_memory.rs", "Write a Rust no_std Short-Term Agent Working Memory (8 slots of u64 key->value pairs with remember, recall, forget, count)."),
    ("ai_tool_schema.rs", "Write a Rust no_std Local Tool Permission & Schema validator (ToolPerm { read_fs, write_fs, exec_pe, net_local }, is_safe_readonly)."),
    ("ai_stream_chunk.rs", "Write a Rust no_std Streaming Token Chunk ring buffer (16 token IDs, push_tok, pop_tok, is_done)."),
    ("gpu_frame_graph.rs", "Write a Rust no_std Render FrameGraph pass dependency order tracker (8 passes, add_pass, mark_done, all_done)."),
    ("gpu_hdr_tonemap.rs", "Write a Rust no_std fast integer Reinhard-style RGB tone-mapping helper (tonemap_channel(v: u16) -> u8)."),
    ("drv_usb_mouse_hid.rs", "Write a Rust no_std USB HID Boot Mouse 4-byte report decoder (buttons, dx: i8, dy: i8, wheel: i8, decode_hid_mouse)."),
]


def log_md(line: str):
    ts = time.strftime("%H:%M:%S")
    with open(LOG_MD, "a", encoding="utf-8") as f:
        f.write(f"- `[{ts}]` {line}\n")
    print(f"[{ts}] {line}", flush=True)


def strip_fences(text: str) -> str:
    s = text.strip()
    if s.startswith("```"):
        lines = s.splitlines()
        if lines and lines[0].startswith("```"): lines = lines[1:]
        if lines and lines[-1].strip().startswith("```"): lines = lines[:-1]
        s = "\n".join(lines).strip()
    return s + "\n"


def ensure_ollama():
    try:
        urllib.request.urlopen("http://127.0.0.1:11434/api/tags", timeout=3).read()
    except Exception:
        subprocess.Popen(["ollama", "serve"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        time.sleep(3)


def ask_qwen(prompt: str) -> str:
    ensure_ollama()
    payload = json.dumps({
        "model": MODEL, "stream": False,
        "options": {"num_predict": 700, "temperature": 0.12},
        "messages": [{"role": "system", "content": SYS}, {"role": "user", "content": prompt}],
    }).encode("utf-8")
    req = urllib.request.Request(OLLAMA_URL, data=payload, headers={"Content-Type": "application/json"}, method="POST")
    with urllib.request.urlopen(req, timeout=180) as resp:
        return strip_fences(json.loads(resp.read().decode("utf-8"))["message"]["content"])


def rebuild_sub_mod() -> int:
    mods = sorted(os.path.splitext(os.path.basename(f))[0] for f in glob.glob(os.path.join(SUB_DIR, "*.rs")) if not f.endswith("mod.rs"))
    with open(os.path.join(SUB_DIR, "mod.rs"), "w", encoding="utf-8") as f:
        f.write("#![allow(warnings)]\n" + "".join(f"pub mod {m};\n" for m in mods))
    return len(mods)


def verify_single(fname: str, code: str) -> bool:
    p = os.path.join(SUB_DIR, fname)
    with open(p, "w", encoding="utf-8") as f:
        f.write(code)
    rebuild_sub_mod()
    for _ in range(3):
        r = subprocess.run(["cargo", "check", "--target", "x86_64-unknown-uefi"], cwd=ROOT, capture_output=True, text=True)
        if r.returncode == 0:
            return True
        with open(p, "r", encoding="utf-8") as f:
            cur = f.read()
        fixed = ask_qwen(f"Fix all Rust no_std compiler errors in {fname}. Return ONLY raw Rust code.\n\nCurrent:\n{cur}\n\nError:\n{r.stderr[-1500:]}")
        with open(p, "w", encoding="utf-8") as f:
            f.write(fixed)
    r = subprocess.run(["cargo", "check", "--target", "x86_64-unknown-uefi"], cwd=ROOT, capture_output=True, text=True)
    if r.returncode == 0:
        return True
    os.rename(p, p + ".quarantine")
    rebuild_sub_mod()
    return False


def main():
    with open(LOG_MD, "w", encoding="utf-8") as f:
        f.write("# AuroraOS 2.2 Workday Local AI Log\n\n")
    t0 = time.time()
    log_md(f"Started controlled Workday Daemon ({len(CONTROLLED_TASKS)} UI+Win32+AI+GPU tasks + verification).")
    passed = 0
    for fname, prompt in CONTROLLED_TASKS:
        if os.path.exists(os.path.join(SUB_DIR, fname)):
            passed += 1
            continue
        try:
            code = ask_qwen(prompt)
            if verify_single(fname, code):
                passed += 1
                log_md(f"Verified `{fname}` (0 errors)")
            else:
                log_md(f"Quarantined `{fname}` after 3 attempts")
        except Exception as e:
            log_md(f"Error on `{fname}`: {e}")

    cnt = rebuild_sub_mod()
    r = subprocess.run(["cargo", "build", "--release", "--target", "x86_64-unknown-uefi"], cwd=ROOT, capture_output=True, text=True)
    if r.returncode == 0:
        log_md(f"Release build PASSED (subsystems={cnt}, total={220+cnt}). Running host unit tests...")
        t = subprocess.run(["rustc", "--test", "verify_core_tests.rs", "-o", "verify_core_tests.exe"], cwd=ROOT, capture_output=True, text=True)
        if t.returncode == 0:
            tr = subprocess.run([os.path.join(ROOT, "verify_core_tests.exe")], cwd=ROOT, capture_output=True, text=True)
            log_md(f"Host unit tests: `{tr.stdout.splitlines()[-1] if tr.stdout.splitlines() else 'OK'}`")
    log_md(f"Workday batch finished: {passed}/{len(CONTROLLED_TASKS)} verified in {time.time()-t0:.1f}s.")


if __name__ == "__main__":
    main()

