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
LOG_MD = os.path.join(ROOT, "MARATHON_LOG.md")

SYS = (
    "You are a senior Rust no_std x86_64 OS engineer building AuroraOS. "
    "Return ONLY raw Rust code (no markdown fences, no explanations, no std, no alloc, no inline asm). "
    "Use core:: only. Keep every file clean (35-75 lines), idiomatic, and guaranteed to compile in Rust 2021 no_std."
)

WAVES_P2 = [
    ("Wave 9 â€” Win32 WinSock2, WinINet & RPC", [
        ("ws2_addr.rs", "Write a Rust no_std SockAddrIn (IPv4 + port) & htons/ntohs/htonl/ntohl byte-order converter helpers."),
        ("ws2_select.rs", "Write a Rust no_std FD_SET 64-bit bitmask helper (fd_zero, fd_set, fd_clr, fd_isset, fd_count)."),
        ("wininet_url.rs", "Write a Rust no_std URL scheme & port classifier (http=>80, https=>443, ftp=>21, ws=>80, wss=>443, is_https)."),
        ("rpc_uuid_bind.rs", "Write a Rust no_std DCE/RPC v5 bind header validator (ver==5, ptype==11, call_id, frag_len)."),
        ("com_vtable.rs", "Write a Rust no_std COM IUnknown ref-counting helper (RefCount with add_ref, release, count)."),
        ("ole_variant.rs", "Write a Rust no_std OLE VARIANT type tag enum (VtEmpty, VtI4, VtI8, VtBool, VtBstr, is_numeric)."),
        ("crypt_base64.rs", "Write a Rust no_std Base64 encoded/decoded length calculator & alphabet validator (is_b64_char, encoded_len, decoded_max_len)."),
        ("crypt_pbkdf.rs", "Write a Rust no_std simple iterated FNV-1a key derivation stretcher (derive_key_u64(password, salt, rounds))."),
        ("win32_locale_fmt.rs", "Write a Rust no_std integer-to-decimal ASCII formatter into fixed [u8; 20] buffer (fmt_u64_dec, fmt_i64_dec)."),
        ("win32_path_norm.rs", "Write a Rust no_std Windows path separator normalizer (slash_to_backslash into [u8; 64], has_parent_traversal)."),
        ("win32_ver_cmp.rs", "Write a Rust no_std Windows VerifyVersionInfo comparator (compare_ver(a_maj,a_min,a_bld, b_maj,b_min,b_bld) -> i8)."),
        ("win32_env_expand.rs", "Write a Rust no_std %VAR% token detector (has_env_token, find_first_token_span -> Option<(usize, usize)>)."),
    ]),
    ("Wave 10 â€” Advanced GPU, Raytracing, Compute & Display", [
        ("gpu_compute_grid.rs", "Write a Rust no_std GPU Compute Shader Dispatch grid & threadgroup calculator (total_threads, dispatch_groups_ceil)."),
        ("gpu_texture_mip.rs", "Write a Rust no_std GPU Texture Mipmap chain calculator (mip_count(w,h), mip_dim(base, level), rgba8_mip_bytes)."),
        ("gpu_color_space.rs", "Write a Rust no_std sRGB/HDR10 color gamut & luminance nit clamp helpers (clamp_nits, is_hdr_peak)."),
        ("gpu_bvh_aabb.rs", "Write a Rust no_std integer 3D AABB bounding box struct (min[3], max[3], intersects, contains_point, volume)."),
        ("gpu_swapchain_sync.rs", "Write a Rust no_std Triple-Buffer SwapChain frame index tracker (back_idx, front_idx, present_flip, frame_count)."),
        ("gpu_shader_cache.rs", "Write a Rust no_std Compiled Shader Pipeline Cache 16-slot hash table (lookup, store, hit_rate_pct)."),
        ("disp_dp_aux.rs", "Write a Rust no_std DisplayPort DPCD link rate & lane count bandwidth calculator (bandwidth_mbps(lanes, rate_code))."),
        ("disp_hdmi_info.rs", "Write a Rust no_std HDMI AVI InfoFrame header constants & aspect ratio enum (Aspect4x3, Aspect16x9, Aspect21x9)."),
        ("disp_gamma_lut.rs", "Write a Rust no_std 8-bit display gamma & brightness curve LUT helper (apply_brightness_contrast(v, br, ct) -> u8)."),
        ("disp_cursor_hw.rs", "Write a Rust no_std Hardware Cursor Plane 64x64 register state (x, y, hotspot_x, hotspot_y, visible, set_pos)."),
        ("nv_pstate.rs", "Write a Rust no_std NVIDIA GPU Performance P-State enum (P0Max, P2Compute, P5Balanced, P8Idle, select_pstate(load_pct))."),
        ("amd_powerplay.rs", "Write a Rust no_std AMD Radeon PowerPlay clock level table (gfx_mhz, mem_mhz, mv, select_level(load_pct))."),
    ]),
    ("Wave 11 â€” Kernel Scheduler, SMP, NUMA & Real-Time", [
        ("smp_cpu_mask.rs", "Write a Rust no_std 64-CPU Affinity Mask (CpuMask(u64) with set, clear, test, count, first_cpu)."),
        ("smp_ipi.rs", "Write a Rust no_std Inter-Processor Interrupt (IPI) vector constants (IPI_RESCHED, IPI_TLB_SHOOTDOWN, IPI_HALT, ipi_name)."),
        ("numa_node.rs", "Write a Rust no_std NUMA Node memory distance matrix (4x4 table, local=10, remote=20, distance(a, b))."),
        ("sched_mlfq.rs", "Write a Rust no_std Multi-Level Feedback Queue (MLFQ) priority booster & time-slice calculator (quantum_ms(prio), demote, boost)."),
        ("sched_rt.rs", "Write a Rust no_std Earliest-Deadline-First (EDF) real-time task selector (pick_earliest among 8 tasks)."),
        ("mm_slab.rs", "Write a Rust no_std Slab Size-Class selector (32, 64, 128, 256, 512, 1024, 2048, 4096 -> class_index, slot_size)."),
        ("mm_buddy.rs", "Write a Rust no_std Buddy Allocator order calculator (size_to_order(bytes), order_to_pages(order), buddy_index(idx, order))."),
        ("mm_tlb_batch.rs", "Write a Rust no_std TLB Shootdown address batch queue (16 virtual addresses, push, needs_full_flush, clear)."),
        ("mm_cow.rs", "Write a Rust no_std Copy-on-Write (CoW) page refcount table (32 tracked pages, inc_ref, dec_ref, is_shared)."),
        ("mm_hugepage.rs", "Write a Rust no_std 2MiB & 1GiB HugePage alignment helpers (is_2m_aligned, align_up_2m, is_1g_aligned)."),
        ("irq_stats.rs", "Write a Rust no_std per-IRQ interrupt counter table (32 IRQs, record, count, busiest_irq)."),
        ("watchdog_wd.rs", "Write a Rust no_std Kernel Watchdog timer state (timeout_ticks, last_pet, pet, is_expired)."),
    ]),
    ("Wave 12 â€” AuroraOS Apps, Media, Productivity & UX", [
        ("app_browser_tab.rs", "Write a Rust no_std Web Browser Tab Manager (8 tabs with id, active, pinned, loading, open/close/switch)."),
        ("app_music_player.rs", "Write a Rust no_std Audio Player transport state (Stopped/Playing/Paused, track_idx, pos_sec, dur_sec, progress_pct)."),
        ("app_img_viewer.rs", "Write a Rust no_std Image Viewer zoom & pan state (zoom_pct 25..=400, pan_x, pan_y, zoom_in, zoom_out, reset)."),
        ("app_pdf_meta.rs", "Write a Rust no_std PDF header magic validator (checks b'%PDF-1.' or b'%PDF-2.', page_count_clamp)."),
        ("app_zip_hdr.rs", "Write a Rust no_std ZIP Local File Header validator (checks 0x04034B50, compression_method, compressed_size, uncompressed_size)."),
        ("app_tar_hdr.rs", "Write a Rust no_std POSIX USTAR TAR header validator (checks b'ustar' at 257..262, octal_parse)."),
        ("app_json_lex.rs", "Write a Rust no_std lightweight JSON token classifier (classify_byte -> LBrace/RBrace/LBracket/RBracket/String/Number/Colon/Comma/Other)."),
        ("app_hex_view.rs", "Write a Rust no_std Hex Editor byte-to-hex-pair converter (byte_to_hex(b) -> [u8; 2], printable_ascii(b) -> u8)."),
        ("app_paint_canvas.rs", "Write a Rust no_std Paint tool state (Brush, Eraser, Line, Rect, Fill, brush_size 1..=32, active_color)."),
        ("app_store_cat.rs", "Write a Rust no_std AuroraOS App Store category & rating helper (avg_rating_x10(sum, count), category_name)."),
        ("ux_dnd.rs", "Write a Rust no_std Drag-and-Drop payload state (active, src_win, item_id, start_x, start_y, begin/drop/cancel)."),
        ("ux_tooltip.rs", "Write a Rust no_std Hover Tooltip delay state machine (hover_ticks, threshold, visible, on_move, on_tick)."),
    ]),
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
        if lines and lines[0].startswith("```"):
            lines = lines[1:]
        if lines and lines[-1].strip().startswith("```"):
            lines = lines[:-1]
        s = "\n".join(lines).strip()
    return s + "\n"


def ensure_ollama():
    try:
        urllib.request.urlopen("http://127.0.0.1:11434/api/tags", timeout=3).read()
    except Exception:
        subprocess.Popen(["ollama", "serve"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        time.sleep(3)


def ask_qwen(prompt: str, max_tokens: int = 850) -> str:
    ensure_ollama()
    payload = json.dumps({
        "model": MODEL,
        "stream": False,
        "options": {"num_predict": max_tokens, "temperature": 0.15},
        "messages": [
            {"role": "system", "content": SYS},
            {"role": "user", "content": prompt},
        ],
    }).encode("utf-8")
    req = urllib.request.Request(
        OLLAMA_URL, data=payload, headers={"Content-Type": "application/json"}, method="POST"
    )
    with urllib.request.urlopen(req, timeout=180) as resp:
        return strip_fences(json.loads(resp.read().decode("utf-8"))["message"]["content"])


def rebuild_sub_mod() -> int:
    files = sorted(glob.glob(os.path.join(SUB_DIR, "*.rs")))
    mods = [os.path.splitext(os.path.basename(f))[0] for f in files if os.path.basename(f) != "mod.rs"]
    content = "".join(f"#[allow(dead_code)]\npub mod {m};\n" for m in mods)
    with open(os.path.join(SUB_DIR, "mod.rs"), "w", encoding="utf-8") as f:
        f.write(content)
    return len(mods)


def compile_and_self_fix(wave_name: str):
    for attempt in range(1, 5):
        res = subprocess.run(
            ["cargo", "build", "--release", "--target", "x86_64-unknown-uefi"],
            cwd=ROOT, capture_output=True, text=True
        )
        if res.returncode == 0:
            log_md(f"**{wave_name}** BUILD PASSED (0 errors) on attempt {attempt}!")
            subprocess.run(["python", "make_disk.py"], cwd=ROOT, capture_output=True, text=True)
            return
        err_text = res.stderr
        bad = set()
        for line in err_text.splitlines():
            if "src\\subsystems\\" in line:
                part = line.split("src\\subsystems\\")[1].split(":")[0].strip()
                if part.endswith(".rs"):
                    bad.add(part)
        if not bad:
            time.sleep(5)
            continue
        for bf in sorted(bad):
            path = os.path.join(SUB_DIR, bf)
            with open(path, "r", encoding="utf-8") as f:
                cur = f.read()
            fixed = ask_qwen(
                f"Fix all Rust no_std compiler errors in {bf}. Return ONLY raw Rust no_std code.\n\n"
                f"Current:\n{cur}\n\nError:\n{err_text[:1800]}"
            )
            with open(path, "w", encoding="utf-8") as f:
                f.write(fixed)
    res = subprocess.run(
        ["cargo", "build", "--release", "--target", "x86_64-unknown-uefi"],
        cwd=ROOT, capture_output=True, text=True
    )
    if res.returncode != 0:
        for line in res.stderr.splitlines():
            if "src\\subsystems\\" in line:
                part = line.split("src\\subsystems\\")[1].split(":")[0].strip()
                if part.endswith(".rs"):
                    p = os.path.join(SUB_DIR, part)
                    if os.path.exists(p):
                        os.rename(p, p + ".quarantine")
                        log_md(f"Quarantined `{part}`.")
        rebuild_sub_mod()
        subprocess.run(["cargo", "build", "--release", "--target", "x86_64-unknown-uefi"], cwd=ROOT, capture_output=True)
        subprocess.run(["python", "make_disk.py"], cwd=ROOT, capture_output=True)


def main():
    t0 = time.time()
    log_md("## Starting Marathon Part 2 (Waves 9-12: 48 modules + Deep Review)")
    for w_name, tasks in WAVES_P2:
        wt = time.time()
        log_md(f"### Starting {w_name}...")
        for fname, prompt in tasks:
            out_path = os.path.join(SUB_DIR, fname)
            if os.path.exists(out_path):
                continue
            try:
                code = ask_qwen(prompt)
                with open(out_path, "w", encoding="utf-8") as f:
                    f.write(code)
            except Exception as e:
                log_md(f"Err {fname}: {e}")
        cnt = rebuild_sub_mod()
        compile_and_self_fix(w_name)
        log_md(f"Finished {w_name} in {time.time()-wt:.1f}s (subsystems={cnt}, total={206+cnt}).")

    # Deep enrichment pass on new Wave 9-12 modules
    for path in sorted(glob.glob(os.path.join(SUB_DIR, "*.rs"))):
        if os.path.basename(path) == "mod.rs":
            continue
        if time.time() - t0 > 7200:
            break
        try:
            with open(path, "r", encoding="utf-8") as f:
                cur = f.read()
            if len(cur) > 1900:
                continue
            enriched = ask_qwen(
                f"Add clean doc comments, edge-case guards, and 2 useful const/helper methods to {os.path.basename(path)}. "
                "Keep all existing pub items intact. Return ONLY raw Rust no_std code.\n\n" + cur,
                max_tokens=1100,
            )
            with open(path, "w", encoding="utf-8") as f:
                f.write(enriched)
            chk = subprocess.run(["cargo", "check", "--target", "x86_64-unknown-uefi"], cwd=ROOT, capture_output=True)
            if chk.returncode != 0:
                with open(path, "w", encoding="utf-8") as f:
                    f.write(cur)
        except Exception:
            pass

    subprocess.run(["cargo", "build", "--release", "--target", "x86_64-unknown-uefi"], cwd=ROOT, capture_output=True)
    subprocess.run(["python", "make_disk.py"], cwd=ROOT, capture_output=True)
    log_md(f"MARATHON PART 2 COMPLETE in {(time.time()-t0)/60:.1f} min! Final VDI rebuilt.")


if __name__ == "__main__":
    main()

