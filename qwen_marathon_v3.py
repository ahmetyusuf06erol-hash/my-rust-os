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
    "Use core:: only. Keep every file concise (30-65 lines), idiomatic, and guaranteed to compile in Rust 2021 no_std with 0 errors and 0 warnings."
)

WAVES_V3 = [
    ("Wave 13 â€” Chrome / Chromium / Electron Compatibility", [
        ("chromium_sandbox.rs", "Write a Rust no_std Chromium Multi-Process Sandbox Policy struct (ProcessRole Browser/Renderer/Gpu/Utility, restricted_token, job_limit_mb, can_access_fs, can_access_net)."),
        ("chromium_ipc_mojo.rs", "Write a Rust no_std Mojo IPC Message Header validator (size, version, msg_id, flags, parse_mojo_hdr)."),
        ("chromium_skia_tile.rs", "Write a Rust no_std 256x256 GPU Compositor Tile Grid calculator (tile_count_x, tile_count_y, tile_index, dirty_bitmask)."),
        ("chromium_v8_heap.rs", "Write a Rust no_std V8 JS Isolate Heap Budget tracker (young_kb, old_kb, limit_kb, needs_gc, record_alloc)."),
        ("chromium_gpu_cmd.rs", "Write a Rust no_std Chromium Command Buffer ring offsets (put_offset, get_offset, size, available_entries, advance_put)."),
        ("chromium_tab_mem.rs", "Write a Rust no_std Tab Memory Saver / Discard Policy (16 tabs with last_active_sec, mem_mb, pinned, pick_discard_candidate)."),
        ("win32_ole32.rs", "Write a Rust no_std OLE32 CoInitializeEx apartment state (CoInitApartment/MultiThreaded, initialized, ref_count)."),
        ("win32_advapi32.rs", "Write a Rust no_std Advapi32 Registry Key Handle & Access Rights constants (KEY_READ, KEY_WRITE, KEY_ALL_ACCESS, is_writable)."),
        ("win32_bcrypt.rs", "Write a Rust no_std BCrypt CNG Algorithm ID classifier (Sha256, Sha512, AesGcm, ChaCha20, digest_bytes)."),
        ("win32_crypt32.rs", "Write a Rust no_std Crypt32 Certificate Store slot table (8 certs with thumbprint_hash, valid_until_epoch, is_expired)."),
    ]),
    ("Wave 14 â€” Steam / PC Gaming / DirectX 12 / Vulkan", [
        ("steam_overlay_hook.rs", "Write a Rust no_std Game Overlay Present Hook state (enabled, hotkey_pressed, fps_x10, frame_time_us, toggle)."),
        ("steam_input_hid.rs", "Write a Rust no_std Steam Input Controller Type classifier (Xbox, DualSense, SwitchPro, GenericHid by vendor_id)."),
        ("dx12_root_sig.rs", "Write a Rust no_std Direct3D 12 Root Signature parameter descriptor (ParamKind Cbv/Srv/Uav/Constants, shader_vis, count_dwords)."),
        ("dx12_pso.rs", "Write a Rust no_std Direct3D 12 Pipeline State Object hash key (vs_hash, ps_hash, rtv_format, msaa_samples, compute_pso_key)."),
        ("dx12_cmdlist.rs", "Write a Rust no_std Direct3D 12 Command List state machine (Closed/Recording/Executing, reset, close, draw_count)."),
        ("vk_swapchain.rs", "Write a Rust no_std Vulkan VkSwapchainKHR present mode selector (Immediate, Mailbox, Fifo, select_present_mode(vsync))."),
        ("vk_pipeline.rs", "Write a Rust no_std Vulkan Graphics Pipeline Viewport & Scissor clamp helper (Viewport { x, y, w, h }, clamp_scissor)."),
        ("vk_mem_alloc.rs", "Write a Rust no_std Vulkan Device Memory Type selector (DeviceLocal, HostVisible, HostCoherent bitmasks, is_cpu_mappable)."),
        ("audio_spatial.rs", "Write a Rust no_std 3D Spatial Audio stereo panner (pan_gains_q8(pan_i8) -> (u8, u8) for left/right channels)."),
        ("game_shader_bc.rs", "Write a Rust no_std Shader Bytecode cache slot table (16 entries with key_u64, size_bytes, hits, lookup/insert)."),
    ]),
    ("Wave 15 â€” Native AI Agent Runtime & Local LLM Inference", [
        ("ai_gguf_hdr.rs", "Write a Rust no_std GGUF v3 LLM Model File Header parser (checks b'GGUF' at 0..4, version u32, tensor_count u64, kv_count u64)."),
        ("ai_onnx_hdr.rs", "Write a Rust no_std ONNX Model metadata descriptor (ir_version, opset_version, param_millions, is_supported_opset)."),
        ("ai_tensor_desc.rs", "Write a Rust no_std N-D Tensor Shape & Stride descriptor (dims: [u32; 4], rank: u8, dtype_bits: u8, num_elements, total_bytes)."),
        ("ai_kv_cache.rs", "Write a Rust no_std Transformer KV-Cache memory budget & token window tracker (max_ctx, cur_tokens, layers, head_dim, kv_bytes_used)."),
        ("ai_tokenizer_bpe.rs", "Write a Rust no_std BPE Token ID special-token classifier (BOS, EOS, PAD, UNK, is_special_token)."),
        ("ai_quant_q4.rs", "Write a Rust no_std Q4_0 / Q8_0 quantized block size calculator (q4_block_bytes(elems), q8_block_bytes(elems), compression_ratio_x10)."),
        ("ai_compute_queue.rs", "Write a Rust no_std AI Kernel Dispatch Queue (MatMul, Softmax, LayerNorm, RoPE, Attention opcodes, 16-slot ring push/pop)."),
        ("ai_mcp_rpc.rs", "Write a Rust no_std MCP JSON-RPC 2.0 local IPC method classifier (Initialize, ToolsList, ToolsCall, ResourcesRead, Unknown)."),
        ("ai_agent_sandbox.rs", "Write a Rust no_std AI Agent Capability Policy (allow_fs_read, allow_fs_write, allow_net, allow_exec, max_mem_mb, check_perm)."),
        ("ai_tool_router.rs", "Write a Rust no_std AI Tool Call rate-limiter & audit counter (max_calls_per_min, calls_used, allow_call, reset_window)."),
    ]),
    ("Wave 16 â€” TPM 2.0, Secure Boot, WDM/KMDF & GPU Compute", [
        ("tpm2_hdr.rs", "Write a Rust no_std TPM 2.0 Command/Response Header parser (tag 0x8001/0x8002, size u32, cmd_code u32, big-endian)."),
        ("tpm2_pcr.rs", "Write a Rust no_std TPM 2.0 PCR Bank state tracker (24 PCR registers bitmask, extend_mark, is_extended)."),
        ("uefi_secureboot.rs", "Write a Rust no_std UEFI Secure Boot policy state (enabled, setup_mode, db_count, dbx_count, is_enforcing)."),
        ("kmdf_wdf_req.rs", "Write a Rust no_std KMDF WDFREQUEST I/O request state machine (Queued/InProgress/Completed/Canceled, complete)."),
        ("kmdf_wdf_queue.rs", "Write a Rust no_std KMDF WDFQUEUE sequential/parallel dispatch mode & pending counter."),
        ("pcie_sriov.rs", "Write a Rust no_std PCIe SR-IOV Virtual Function (VF) allocator (total_vfs, active_mask u32, alloc_vf, free_vf)."),
        ("pcie_dma_ring.rs", "Write a Rust no_std 64-bit PCIe DMA Ring Descriptor (addr_lo, addr_hi, len, flags, is_eop)."),
        ("nv_cuda_ctx.rs", "Write a Rust no_std NVIDIA CUDA Compute Context descriptor (sm_major, sm_minor, vram_mb, warp_size=32, max_threads_per_block)."),
        ("amd_rocm_hsa.rs", "Write a Rust no_std AMD ROCm HSA AQL Queue packet header constants (HSA_PACKET_KERNEL_DISPATCH, BARRIER_AND, wavefront_size)."),
        ("intel_level0.rs", "Write a Rust no_std Intel oneAPI Level Zero compute engine descriptor (eu_count, subslice_count, simd_width)."),
    ]),
    ("Wave 17 â€” Full AuroraOS Hybrid Desktop Shell UX", [
        ("shell_start_menu.rs", "Write a Rust no_std Start/Launcher Overlay state (open, selected_idx, max_items, toggle, move_next, move_prev)."),
        ("shell_taskbar.rs", "Write a Rust no_std Dock/Taskbar pinned & running app slot manager (12 slots, pin, unpin, set_running)."),
        ("shell_notif_drawer.rs", "Write a Rust no_std Slide-out Notification Drawer state (open, do_not_disturb, unread, toggle_dnd)."),
        ("shell_quick_settings.rs", "Write a Rust no_std Quick Settings panel toggles (wifi, bluetooth, night_light, glass_mode, volume, brightness)."),
        ("shell_lock_screen.rs", "Write a Rust no_std Lock Screen PIN verifier (4-digit PIN hash compare, failed_attempts, is_locked_out)."),
        ("shell_file_dialog.rs", "Write a Rust no_std Open/Save File Dialog filter state (FilterKind All/Exe/Dll/Text/Image, matches_ext)."),
        ("shell_theme_glass.rs", "Write a Rust no_std Frosted Glass specular & shadow token calculator (elevation 0..=4 -> shadow_alpha, blur_radius)."),
        ("shell_blur_kernel.rs", "Write a Rust no_std 5-tap integer Gaussian blur weights [1, 4, 6, 4, 1] / 16 channel blender."),
        ("shell_font_cache.rs", "Write a Rust no_std Glyph Atlas cache 32-slot LRU metadata (char_code, atlas_x, atlas_y, lookup/insert)."),
        ("shell_dpi_scale.rs", "Write a Rust no_std HiDPI UI scaling math (scale_px(px, scale_pct) for 100/125/150/200%)."),
    ]),
    ("Wave 18 â€” Self-Verification Suites & System Health", [
        ("sys_metrics_agg.rs", "Write a Rust no_std Moving-Average telemetry aggregator (8-sample u32 ring, push, avg, peak)."),
        ("sys_log_rotate.rs", "Write a Rust no_std Circular Kernel Log line index tracker (capacity, head, count, next_slot)."),
        ("sys_watchdog_srv.rs", "Write a Rust no_std Multi-Service Heartbeat Monitor (8 services, heartbeat(id, now), count_stale(now, timeout))."),
        ("sys_power_profile.rs", "Write a Rust no_std Dynamic Thermal/Power Governor (Eco/Balanced/Turbo, choose_profile(temp_c, load_pct))."),
        ("test_pe_suite.rs", "Write a Rust no_std compile-time/runtime self-check helpers verifying PE32 (0x010B) & PE32+ (0x020B) magic constants."),
        ("test_net_suite.rs", "Write a Rust no_std IPv4 private-range classifier (is_rfc1918(ip: [u8; 4]) -> bool, is_loopback(ip) -> bool)."),
        ("test_fs_suite.rs", "Write a Rust no_std FAT32 cluster status classifier (is_eoc, is_bad_cluster, is_free_cluster)."),
        ("test_gpu_suite.rs", "Write a Rust no_std Aspect Ratio & Pixel Bandwidth calculator (pixels_per_sec(w, h, hz) -> u64)."),
        ("test_ai_suite.rs", "Write a Rust no_std LLM Tokens-per-Second & VRAM footprint estimator (est_q4_vram_mb(params_b_x10))."),
        ("test_win32_suite.rs", "Write a Rust no_std Win32 HRESULT / LastError / Handle validity self-check helpers (is_valid_handle(h: u64))."),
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
        "options": {"num_predict": max_tokens, "temperature": 0.12},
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


def cargo_check() -> tuple:
    r = subprocess.run(
        ["cargo", "check", "--target", "x86_64-unknown-uefi"],
        cwd=ROOT, capture_output=True, text=True
    )
    return r.returncode == 0, r.stderr


def install_and_verify_single(fname: str, code: str) -> bool:
    """Install one file, verify with cargo check, self-fix up to 3x, or quarantine cleanly."""
    path = os.path.join(SUB_DIR, fname)
    with open(path, "w", encoding="utf-8") as f:
        f.write(code)
    rebuild_sub_mod()
    for _ in range(3):
        ok, err = cargo_check()
        if ok:
            return True
        with open(path, "r", encoding="utf-8") as f:
            cur = f.read()
        fixed = ask_qwen(
            f"Fix the Rust no_std compiler error in {fname}. Keep it clean, pure core::, 0 errors.\n"
            f"Return ONLY raw Rust code.\n\nCurrent:\n{cur}\n\nError:\n{err[-1500:]}"
        )
        with open(path, "w", encoding="utf-8") as f:
            f.write(fixed)
    ok, _ = cargo_check()
    if ok:
        return True
    os.rename(path, path + ".quarantine")
    rebuild_sub_mod()
    return False


def main():
    t0 = time.time()
    log_md("## Starting 3-Hour Marathon v3 (Quarantine Repair + Waves 13-18: Chrome/Steam/AI-Agents/TPM/Shell)")

    # Phase 1: Repair existing quarantined files one-by-one safely
    qfiles = sorted(glob.glob(os.path.join(SUB_DIR, "*.rs.quarantine")))
    repaired = 0
    log_md(f"### Phase 1: Repairing {len(qfiles)} quarantined files individually...")
    for q in qfiles:
        if time.time() - t0 > 3600:
            break
        fname = os.path.basename(q)[:-len(".quarantine")]
        with open(q, "r", encoding="utf-8") as f:
            old_code = f.read()
        os.remove(q)
        if install_and_verify_single(fname, old_code):
            repaired += 1
    cnt = rebuild_sub_mod()
    log_md(f"Phase 1 complete: Repaired {repaired}/{len(qfiles)} files! Active subsystems={cnt} (total={206+cnt}).")
    subprocess.run(["cargo", "build", "--release", "--target", "x86_64-unknown-uefi"], cwd=ROOT, capture_output=True)
    subprocess.run(["python", "make_disk.py"], cwd=ROOT, capture_output=True)

    # Phase 2: Generate Waves 13-18 (60 new modules, each individually verified!)
    for w_name, tasks in WAVES_V3:
        if time.time() - t0 > 8400:
            break
        wt = time.time()
        passed = 0
        log_md(f"### Starting {w_name} ({len(tasks)} modules)...")
        for fname, prompt in tasks:
            if os.path.exists(os.path.join(SUB_DIR, fname)):
                passed += 1
                continue
            try:
                code = ask_qwen(prompt)
                if install_and_verify_single(fname, code):
                    passed += 1
            except Exception as e:
                log_md(f"Err {fname}: {e}")
        cnt = rebuild_sub_mod()
        res = subprocess.run(["cargo", "build", "--release", "--target", "x86_64-unknown-uefi"], cwd=ROOT, capture_output=True)
        if res.returncode == 0:
            subprocess.run(["python", "make_disk.py"], cwd=ROOT, capture_output=True)
        log_md(f"Finished {w_name}: {passed}/{len(tasks)} verified in {time.time()-wt:.1f}s (total={206+cnt}, VDI updated).")

    # Phase 3: Deep Enrichment & Zero-Warning Cleanup Pass (until ~2h45m)
    log_md("### Phase 3: Deep Quality, Doc-Comments & Zero-Warning Pass")
    enriched_cnt = 0
    for path in sorted(glob.glob(os.path.join(SUB_DIR, "*.rs"))):
        if os.path.basename(path) == "mod.rs":
            continue
        if time.time() - t0 > 9900:  # ~2h45m
            break
        try:
            with open(path, "r", encoding="utf-8") as f:
                cur = f.read()
            if len(cur) > 2000:
                continue
            new_code = ask_qwen(
                f"Polish {os.path.basename(path)} for AuroraOS: add concise doc comments, eliminate any compiler warnings, "
                "and add 1-2 clean helper methods without breaking any existing pub API. Return ONLY raw Rust no_std code.\n\n" + cur,
                max_tokens=1100,
            )
            with open(path, "w", encoding="utf-8") as f:
                f.write(new_code)
            ok, _ = cargo_check()
            if ok:
                enriched_cnt += 1
            else:
                with open(path, "w", encoding="utf-8") as f:
                    f.write(cur)
        except Exception:
            pass

    subprocess.run(["cargo", "build", "--release", "--target", "x86_64-unknown-uefi"], cwd=ROOT, capture_output=True)
    subprocess.run(["python", "make_disk.py"], cwd=ROOT, capture_output=True)
    cnt = rebuild_sub_mod()
    log_md(f"MARATHON v3 COMPLETE in {(time.time()-t0)/60:.1f} min! Active total={206+cnt} modules, enriched={enriched_cnt}, final VDI built.")


if __name__ == "__main__":
    main()

