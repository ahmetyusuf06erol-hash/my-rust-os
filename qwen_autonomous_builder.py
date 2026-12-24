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
LOG_MD = os.path.join(ROOT, "AUTONOMOUS_LOG.md")

SYS = (
    "You are a senior Rust no_std x86_64 OS engineer building AuroraOS 2.3. "
    "Return ONLY raw Rust code (no markdown fences, no explanations, no std, no alloc, no inline asm). "
    "Use core:: only. Keep every file concise (25-55 lines), clean, and guaranteed to compile in Rust 2021 no_std."
)

TASKS = [
    # Track A â€” Desktop UX & Rich Apps
    ("ux_paint_grid.rs", "Write a Rust no_std 32x16 pixel-art Paint Canvas buffer (pixels: [u32; 512], set_px, get_px, clear, active_color)."),
    ("ux_audio_viz.rs", "Write a Rust no_std 8-bar Audio Spectrum Visualizer height smoother (bars: [u8; 8], update_target, decay_step)."),
    ("ux_cal_grid.rs", "Write a Rust no_std Calendar month grid helper (first_weekday_offset, days_count(year, month), cell_day(row, col))."),
    ("ux_file_op.rs", "Write a Rust no_std File Copy/Move Progress tracker (total_bytes, done_bytes, pct_complete, is_finished)."),
    ("ux_term_tabs.rs", "Write a Rust no_std 4-tab Terminal Switcher state (active_tab, open_mask, open_tab, close_tab, next_tab)."),
    ("ux_aero_snap.rs", "Write a Rust no_std Aero Snap Target Rect calculator (snap_left_rect, snap_right_rect, snap_max_rect for sw, sh)."),
    ("ux_lock_pin.rs", "Write a Rust no_std 4-digit Lock Screen PIN entry buffer (digits: [u8; 4], len, push, clear, matches(expected))."),
    ("ux_quick_panel.rs", "Write a Rust no_std Quick Settings Drawer toggle matrix (wifi, bt, blur, night_light, dnd, toggle_idx)."),
    ("ux_notif_list.rs", "Write a Rust no_std 6-item Notification Center feed (codes: [u16; 6], count, push, clear_all)."),
    ("ux_vdesk_mgr.rs", "Write a Rust no_std 4-Workspace Virtual Desktop state (active, window_ws: [u8; 6], switch, move_win)."),
    # Track B â€” Win32 / Win64 / Steam / Chrome Compatibility
    ("win32_crypt_rng.rs", "Write a Rust no_std BCryptGenRandom deterministic Xorshift64 byte filler (fill_bytes(&mut self, out: &mut [u8]))."),
    ("win32_reg_hive.rs", "Write a Rust no_std Windows Registry Root Hive enum (Hkcr, Hkcu, Hklm, Hku, from_handle(h: u64))."),
    ("win32_pipe_cli.rs", "Write a Rust no_std Named Pipe Client state (Disconnected/Connected/Broken, connect, disconnect, bytes_tx)."),
    ("win32_con_color.rs", "Write a Rust no_std Win32 Console 4-bit color attribute to 24-bit RGB mapper (attr_to_rgb(attr: u8) -> u32)."),
    ("win32_wnd_style.rs", "Write a Rust no_std Win32 WS_* Window Style bitflags (WS_VISIBLE, WS_BORDER, WS_CAPTION, WS_SYSMENU, has_caption)."),
    ("steam_ach_store.rs", "Write a Rust no_std Steam-style Achievement bitmask tracker (unlocked: u64, unlock(id), is_unlocked(id), count)."),
    ("dx12_fence_sync.rs", "Write a Rust no_std D3D12 Fence timeline wait/signal helper (current, target, signal, is_reached)."),
    ("vk_cmd_pool.rs", "Write a Rust no_std Vulkan Command Pool buffer slot allocator (used_mask: u32, alloc_buf, reset_all, active_count)."),
    ("chr_cookie_jar.rs", "Write a Rust no_std Browser Cookie expiration & SameSite enum (Strict/Lax/None, is_expired(now, exp))."),
    ("chr_net_cache.rs", "Write a Rust no_std 8-slot HTTP Cache metadata table (url_hash, etag_hash, size, lookup, store)."),
    # Track C â€” Native AI Agent & Hardware Drivers
    ("ai_embed_dot.rs", "Write a Rust no_std integer Q8 vector dot-product similarity helper (dot_i8(a: &[i8], b: &[i8]) -> i32)."),
    ("ai_softmax_q16.rs", "Write a Rust no_std integer argmax & top-k score helper (argmax_i32(scores: &[i32]) -> Option<usize>)."),
    ("ai_rag_index.rs", "Write a Rust no_std 16-document local RAG chunk hash index (doc_id, score, insert, best_doc_id)."),
    ("ai_agent_plan.rs", "Write a Rust no_std 8-step Autonomous Agent Plan checklist (StepState Pending/Running/Done/Failed, advance, done_count)."),
    ("ai_mcp_tools.rs", "Write a Rust no_std MCP Tool Registry (8 tool IDs with enabled flags, enable, disable, is_enabled, count_enabled)."),
    ("drv_nvme_io.rs", "Write a Rust no_std NVMe Namespace LBA block size helper (lba_bytes(shift: u8), blocks_for_bytes(bytes, shift))."),
    ("drv_xhci_ring.rs", "Write a Rust no_std USB xHCI Transfer Request Block (TRB) ring pointer (enqueue, cycle_bit, advance)."),
    ("drv_e1000_tx.rs", "Write a Rust no_std Intel E1000 TX descriptor ring index tracker (tail, head, size, can_send, push)."),
    ("drv_hda_stream.rs", "Write a Rust no_std Intel HDA Audio Stream format encoder (pcm_format_word(rate_48k: bool, bits_16: bool, ch: u8) -> u16)."),
    ("drv_gpu_vblank.rs", "Write a Rust no_std GPU VBlank frame counter & 60Hz pacing tracker (vblank_count, on_vblank, elapsed_ms_60hz)."),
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
        "options": {"num_predict": 650, "temperature": 0.12},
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
        f.write("# AuroraOS 2.3 Autonomous Local Qwen Log\n\n")
    t0 = time.time()
    log_md(f"Starting 30-module autonomous build on local `{MODEL}` (0 cloud tokens).")
    passed = 0
    for idx, (fname, prompt) in enumerate(TASKS, 1):
        if os.path.exists(os.path.join(SUB_DIR, fname)):
            passed += 1
            continue
        try:
            code = ask_qwen(prompt)
            if verify_single(fname, code):
                passed += 1
                log_md(f"[{idx:02d}/30] Verified `{fname}` (0 errors)")
            else:
                log_md(f"[{idx:02d}/30] Quarantined `{fname}`")
        except Exception as e:
            log_md(f"[{idx:02d}/30] Error `{fname}`: {e}")

    cnt = rebuild_sub_mod()
    r = subprocess.run(["cargo", "build", "--release", "--target", "x86_64-unknown-uefi"], cwd=ROOT, capture_output=True, text=True)
    log_md(f"Final Release Build: {'PASSED' if r.returncode == 0 else 'FAILED'} | Active total={220+cnt} modules | Verified={passed}/30 in {time.time()-t0:.1f}s.")


if __name__ == "__main__":
    main()

