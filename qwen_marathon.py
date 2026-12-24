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
MAIN_RS = os.path.join(ROOT, "src", "main.rs")
LOG_MD = os.path.join(ROOT, "MARATHON_LOG.md")

SYS = (
    "You are a senior Rust no_std x86_64 OS engineer building AuroraOS (a clean-room Windows NT/Win32/Win64 compatible OS). "
    "Return ONLY raw Rust code (no markdown fences, no explanations, no std, no alloc, no inline asm). "
    "Use core:: only. Write clean, thorough, well-structured Rust 2021 no_std code (40-85 lines) with helper methods and constants."
)

# 8 deep engineering waves (~120 modules + self-review & enrichment passes)
WAVES = [
    ("Wave 1 â€” Win32 Core & NTDLL ABI", [
        ("ntdll_ldr.rs", "Write a Rust no_std NTDLL PE Loader state machine (LdrLoadDll/LdrGetProcedureAddress tracking table for 16 loaded DLLs with ref_count, base_va, entry_va, load/unload/find)."),
        ("ntdll_rtl_str.rs", "Write a Rust no_std RtlInitUnicodeString / ANSI_STRING / UNICODE_STRING helper struct with length, max_length, case-insensitive ASCII compare, and prefix/suffix checks."),
        ("ntdll_rtl_list.rs", "Write a Rust no_std fixed-capacity doubly-linked index list (LIST_ENTRY style, 32 nodes) with insert_head, insert_tail, remove, and is_empty."),
        ("ntdll_rtl_avl.rs", "Write a Rust no_std fixed-capacity sorted key-value table (RTL_AVL_TABLE style, 32 u64->u64 entries) with binary search lookup, insert, and remove."),
        ("ntdll_ntstatus.rs", "Write a Rust no_std comprehensive NTSTATUS code & HRESULT mapper (STATUS_SUCCESS, STATUS_PENDING, STATUS_ACCESS_DENIED, STATUS_OBJECT_NAME_NOT_FOUND, STATUS_NO_MEMORY, STATUS_NOT_IMPLEMENTED, nt_success, to_win32_error)."),
        ("k32_process.rs", "Write a Rust no_std Win32 Process Creation & ExitCode table (CreateProcessA/GetExitCodeProcess/TerminateProcess state for 16 processes with pid, parent_pid, exit_code, priority_class)."),
        ("k32_thread_pool.rs", "Write a Rust no_std Win32 Thread Pool work item queue (SubmitThreadpoolWork for 16 work items with fn_ptr, ctx, state, submit, pop_next, complete)."),
        ("k32_file_io.rs", "Write a Rust no_std Win32 File Handle Table (CreateFileA/ReadFile/WriteFile/SetFilePointerEx metadata for 16 open handles with access_mask, pos, size, flags)."),
        ("k32_console_ext.rs", "Write a Rust no_std Win32 Console Mode & Input Event Queue (KEY_EVENT_RECORD ring of 32 events with push_key, pop_key, mode flags)."),
        ("k32_time_ext.rs", "Write a Rust no_std Windows FILETIME (100ns since 1601) & SYSTEMTIME converter helpers (filetime_from_unix_secs, unix_from_filetime, systemtime_valid)."),
        ("k32_pipe_srv.rs", "Write a Rust no_std Win32 Named Pipe Server table (CreateNamedPipeA/ConnectNamedPipe for 8 pipes with state, bytes_avail, client_pid)."),
        ("k32_mem_map.rs", "Write a Rust no_std Win32 VirtualProtect / VirtualQuery memory region tracker (32 regions with base, size, protect_flags, state, query_addr)."),
    ]),
    ("Wave 2 â€” Win32 GUI, User32, GDI32 & DirectX", [
        ("u32_wndclass.rs", "Write a Rust no_std User32 WNDCLASSA registry (RegisterClassA/UnregisterClassA for 16 classes with hash, wndproc_va, style, bg_color)."),
        ("u32_msg_loop.rs", "Write a Rust no_std User32 GetMessage/PeekMessage/PostMessage queue (32 MSG structs with hwnd, msg_id, wparam, lparam, post, peek, get)."),
        ("u32_menu.rs", "Write a Rust no_std Win32 HMENU popup & menu bar item table (16 items with id, enabled, checked, separator, enable/check/find)."),
        ("u32_caret.rs", "Write a Rust no_std Win32 Text Caret blink & position controller (CreateCaret/SetCaretPos/ShowCaret with x, y, w, h, visible, blink_tick)."),
        ("u32_scroll.rs", "Write a Rust no_std Win32 ScrollBar range & thumb calculator (min, max, page, pos, clamp_pos, thumb_offset_px)."),
        ("gdi_surface.rs", "Write a Rust no_std GDI DIB Section / Bitmap Surface descriptor (width, height, stride, bpp, pixel_offset, clip_rect)."),
        ("gdi_path.rs", "Write a Rust no_std 2D Vector Path point buffer (32 integer points with move_to, line_to, bounding_box, clear)."),
        ("dxgi_adapter.rs", "Write a Rust no_std DXGI Adapter & Output mode enumeration table (8 display modes: 800x600, 1024x768, 1280x720, 1920x1080, 2560x1440, 3840x2160, find_best)."),
        ("d3d11_pipeline.rs", "Write a Rust no_std Direct3D 11 Pipeline State descriptor (BlendMode, CullMode, DepthFunc, Topology, PipelineState struct with defaults)."),
        ("d3d12_heap.rs", "Write a Rust no_std Direct3D 12 Descriptor Heap & Command Allocator tracker (HeapType CBV/SRV/UAV/RTV/DSV, alloc_slot, free_slot, used_count)."),
        ("vulkan_icd.rs", "Write a Rust no_std Vulkan ICD PhysicalDevice & QueueFamily descriptor (graphics, compute, transfer flags, vram_mb, api_version_make)."),
        ("shader_ir.rs", "Write a Rust no_std DXBC/SPIR-V shader header validator (is_dxbc_magic b'DXBC', is_spirv_magic 0x07230203, shader_stage_name)."),
    ]),
    ("Wave 3 â€” GPU, PCIe, NVIDIA/AMD/Intel & Hardware Bus", [
        ("nv_gsp_rpc.rs", "Write a Rust no_std NVIDIA GSP-RM RPC message header builder & validator (seq, func_id, length, checksum, is_valid)."),
        ("nv_display_ctrl.rs", "Write a Rust no_std NVIDIA Display Engine head/CRTC timing struct (hactive, vactive, refresh_hz, pixel_clock_khz, mode_1080p60)."),
        ("amd_smu_msg.rs", "Write a Rust no_std AMD Radeon SMU (System Management Unit) power/clock message constants & fan curve helper (temp_to_fan_pct)."),
        ("amd_sdma_ring.rs", "Write a Rust no_std AMD SDMA (System DMA) copy packet builder (src_va, dst_va, count_bytes, ring push/pop for 16 packets)."),
        ("intel_guc_ctb.rs", "Write a Rust no_std Intel GuC Command Transport Buffer descriptor (head, tail, size, space_available, advance_tail)."),
        ("pcie_aer.rs", "Write a Rust no_std PCIe Advanced Error Reporting (AER) uncorrectable/correctable status decoder (decode_uncorr_flags)."),
        ("pcie_power.rs", "Write a Rust no_std PCIe Power Management (D0/D1/D2/D3hot/D3cold) state transition validator."),
        ("acpi_hpet.rs", "Write a Rust no_std HPET (High Precision Event Timer) register offsets & femtosecond-to-nanosecond tick converter."),
        ("acpi_ec.rs", "Write a Rust no_std ACPI Embedded Controller (EC) status flag constants (OBF, IBF, CMD, BURST, SCI_EVT) and helper predicates."),
        ("usb_ehci.rs", "Write a Rust no_std USB 2.0 EHCI Queue Head & Transfer Descriptor status flag decoder."),
        ("usb_msc.rs", "Write a Rust no_std USB Mass Storage Bulk-Only Transport CBW (Command Block Wrapper) 31-byte builder (signature 0x43425355)."),
        ("usb_hid_kbd.rs", "Write a Rust no_std USB HID Boot Keyboard 8-byte report decoder (modifiers, 6 keycodes, hid_usage_to_ascii)."),
    ]),
    ("Wave 4 â€” Storage, Filesystems (NTFS / FAT32 / ExFAT / GPT)", [
        ("gpt_parser.rs", "Write a Rust no_std GUID Partition Table (GPT) header validator (checks b'EFI PART', revision, partition_count, lba_range_valid)."),
        ("mbr_parser.rs", "Write a Rust no_std MBR partition table parser (checks 0x55AA at 510..512, parses 4 partition entries: bootable, ptype, lba_start, sectors)."),
        ("ntfs_bpb.rs", "Write a Rust no_std NTFS Boot Sector (BPB) parser (checks b'NTFS    ' at 3..11, bytes_per_sector, sectors_per_cluster, mft_cluster)."),
        ("ntfs_mft.rs", "Write a Rust no_std NTFS MFT Record header parser (checks b'FILE' magic, flags in_use/directory, first_attr_off, used_size)."),
        ("exfat_bpb.rs", "Write a Rust no_std ExFAT Boot Sector validator (checks b'EXFAT   ' at 3..11, sector_shift, cluster_shift, fat_offset)."),
        ("vfs_mount.rs", "Write a Rust no_std VFS Mount Table (8 mount points with FsKind Fat32/Ntfs/ExFat/RamFs, drive_letter, active, resolve_drive)."),
        ("vfs_inode.rs", "Write a Rust no_std VFS Inode Cache (32 cached inodes with id, size, is_dir, flags, lookup/insert/evict)."),
        ("vfs_journal.rs", "Write a Rust no_std Filesystem Write-Ahead Journal ring (16 transactions with tx_id, lba, committed, begin/commit/pending_count)."),
        ("io_elevator.rs", "Write a Rust no_std Disk I/O Elevator / Sector Request Scheduler (16 pending LBA requests, insert, pop_nearest_lba)."),
        ("iso9660_pvd.rs", "Write a Rust no_std ISO-9660 Primary Volume Descriptor validator (checks type==1 and b'CD001' at 1..6, volume_space_size)."),
        ("ramdisk_fs.rs", "Write a Rust no_std In-Memory RamDisk file directory table (16 files with name_hash, offset, size, create/find/delete)."),
        ("blk_partition.rs", "Write a Rust no_std Block Device partition offset & bounds translator (translate_lba checking lba < sector_count)."),
    ]),
    ("Wave 5 â€” Networking Stack (Ethernet / IPv6 / TCP / TLS / HTTP / SMB)", [
        ("net_eth.rs", "Write a Rust no_std Ethernet II Frame header parser (dst_mac, src_mac, ethertype, is_broadcast, is_multicast)."),
        ("net_ipv6.rs", "Write a Rust no_std IPv6 40-byte header parser (version==6, payload_len, next_header, hop_limit, src/dst 16-byte addrs)."),
        ("net_tcp_cong.rs", "Write a Rust no_std TCP Reno Congestion Control state (cwnd, ssthresh, mss, on_ack, on_loss)."),
        ("net_route.rs", "Write a Rust no_std IPv4 Longest-Prefix-Match Routing Table (8 routes with dest, mask, gateway, iface, lookup)."),
        ("net_nat.rs", "Write a Rust no_std Port-Address Translation (NAT) 16-entry session table (proto, lan_port, wan_port, allocate/lookup)."),
        ("net_dns_cache.rs", "Write a Rust no_std DNS A-Record 16-entry TTL cache (name_hash, ipv4, ttl_secs, insert/lookup/tick)."),
        ("net_http_resp.rs", "Write a Rust no_std HTTP/1.1 response status parser (parses b'HTTP/1.1 200' -> Some(200), header_end_offset finding b'\\r\\n\\r\\n')."),
        ("net_ws_frame.rs", "Write a Rust no_std WebSocket RFC6455 frame header parser (fin, opcode, masked, payload_len)."),
        ("net_smb2.rs", "Write a Rust no_std SMB2/3 Windows File Sharing header validator (magic 0xFE,'S','M','B', command, message_id, status)."),
        ("net_ntp.rs", "Write a Rust no_std NTP v4 48-byte timestamp extractor (extract_tx_secs converting 1900 epoch to Unix 1970 epoch)."),
        ("net_firewall.rs", "Write a Rust no_std Packet Filter Firewall rule table (16 rules with allow/deny, proto, port, evaluate)."),
        ("net_qos.rs", "Write a Rust no_std Token Bucket QoS rate limiter (tokens, capacity, rate_per_tick, refill, consume)."),
    ]),
    ("Wave 6 â€” Security, Crypto, Virtualization & Sandboxing", [
        ("sec_sha256_state.rs", "Write a Rust no_std SHA-256 initial hash constants & message schedule helper (ch, maj, sigma0, sigma1, rotr32)."),
        ("sec_chacha.rs", "Write a Rust no_std ChaCha20 quarter_round pure function & 16-word state initializer (constants b'expand 32-byte k')."),
        ("sec_hmac_tag.rs", "Write a Rust no_std constant-time byte slice equality comparator (ct_eq_bytes) & zeroize helper."),
        ("sec_aslr.rs", "Write a Rust no_std Kernel/User ASLR base address randomizer (page-aligned 4KiB slide within safe canonical range)."),
        ("sec_dep_nx.rs", "Write a Rust no_std W^X (Write XOR Execute) page protection validator (is_wx_violation, enforce_nx)."),
        ("sec_sandbox.rs", "Write a Rust no_std AppContainer Capability Sandbox bitmask (CAP_NET, CAP_FS_READ, CAP_FS_WRITE, CAP_GPU, CAP_AUDIO, check_cap)."),
        ("sec_uac.rs", "Write a Rust no_std User Account Control (UAC) elevation policy evaluator (IntegrityLevel Low/Medium/High/System, can_access)."),
        ("sec_cert_x509.rs", "Write a Rust no_std ASN.1 DER Tag-Length header parser (tag, length, header_bytes, is_sequence)."),
        ("virt_vmx.rs", "Write a Rust no_std Intel VT-x / AMD-V CPUID hypervisor presence & feature bit decoder (is_vmx_supported, is_svm_supported)."),
        ("virt_virtio_vq.rs", "Write a Rust no_std VirtIO Split Virtqueue index & descriptor flag constants (VRING_DESC_F_NEXT, WRITE, INDIRECT, ring_wrap)."),
        ("sec_audit.rs", "Write a Rust no_std Security Audit Event log ring (16 events with timestamp, uid, action_code, allowed, record/count_denied)."),
        ("sec_keyring.rs", "Write a Rust no_std OS Credential Keyring metadata table (8 slots with id_hash, sealed, locked, lock_all)."),
    ]),
    ("Wave 7 â€” Multimedia, Audio, Input & Game Compatibility", [
        ("aud_mixer_pcm.rs", "Write a Rust no_std 16-bit signed PCM audio sample mixer (mix_i16_saturating, apply_gain_q8, mix_buffers)."),
        ("aud_wav_hdr.rs", "Write a Rust no_std RIFF WAVE (.wav) header parser (checks b'RIFF' & b'WAVE', channels, sample_rate, bits_per_sample)."),
        ("img_bmp.rs", "Write a Rust no_std Windows BMP image header parser (checks b'BM', pixel_offset, width, height, bpp)."),
        ("img_tga.rs", "Write a Rust no_std TGA image header parser (image_type, width, height, bpp, is_uncompressed_rgb)."),
        ("img_scale.rs", "Write a Rust no_std Nearest-Neighbor 2D image coordinate scaler (map_coord(dst, dst_len, src_len) -> usize, safe against 0)."),
        ("inp_keymap_tr.rs", "Write a Rust no_std Turkish-Q & US-QWERTY scancode set 1 to ASCII mapper (scancode_to_ascii_trq, shifted support)."),
        ("inp_gesture.rs", "Write a Rust no_std Touchpad/Mouse drag & double-click detector (is_double_click, drag_distance_sq)."),
        ("inp_gamepad.rs", "Write a Rust no_std Analog stick deadzone & normalization helper (apply_deadzone(raw: i16, dz: i16) -> i16)."),
        ("game_fps_limit.rs", "Write a Rust no_std Frame Pacing & FPS Counter calculator (target_frame_us(fps), compute_fps(frames, elapsed_ms))."),
        ("game_vrr.rs", "Write a Rust no_std Adaptive Sync / FreeSync / G-Sync VRR refresh range validator (min_hz, max_hz, clamp_hz, in_vrr_range)."),
        ("font_ttf_hdr.rs", "Write a Rust no_std TrueType (.ttf/.otf) Offset Table header validator (sfnt_version 0x00010000 or b'OTTO', num_tables)."),
        ("ui_layout_flex.rs", "Write a Rust no_std Horizontal/Vertical Flex Box layout solver (compute_item_pos for N equal or padded children)."),
    ]),
    ("Wave 8 â€” AuroraOS Desktop Apps, Services & Diagnostics", [
        ("desk_workspace.rs", "Write a Rust no_std Virtual Desktop Workspace manager (4 workspaces, active_idx, switch_to, assign_window)."),
        ("desk_wallpaper.rs", "Write a Rust no_std Procedural Aurora Wallpaper palette preset table (6 curated gradients: Midnight, Aurora, Daylight, Sunset, Obsidian, Frost)."),
        ("desk_dock_anim.rs", "Write a Rust no_std macOS Dock magnification curve calculator (icon_scale_pct(dist_px) returning 100..=145 smoothly)."),
        ("desk_tiling.rs", "Write a Rust no_std Master-Stack Auto-Tiling window layout calculator (tile_rect(idx, total, area_x, area_y, area_w, area_h))."),
        ("desk_alt_tab.rs", "Write a Rust no_std Alt+Tab Window Switcher MRU (Most Recently Used) order list for 8 window IDs (focus, cycle_next)."),
        ("desk_spotlight.rs", "Write a Rust no_std Unified Spotlight Search ranker (scores exact match=100, prefix=75, substring=40, none=0, case-insensitive)."),
        ("diag_mem_test.rs", "Write a Rust no_std RAM pattern integrity verifier (walking-ones / 0xAA55 pattern check on a mutable u32 slice)."),
        ("diag_bench.rs", "Write a Rust no_std Micro-benchmark statistics accumulator (min, max, sum, count, avg, ops_per_sec)."),
        ("diag_boot_log.rs", "Write a Rust no_std Structured Boot Stage Timing Log (16 stages with stage_id, tsc_delta, ok, record/all_ok)."),
        ("sys_update.rs", "Write a Rust no_std Semantic Version comparator (SemVer major.minor.patch, is_newer_than) for AuroraOS OTA updates."),
        ("sys_crash_dump.rs", "Write a Rust no_std MiniDump crash register snapshot struct (rip, rsp, rbp, cr2, err_code, vector, format_summary_code)."),
        ("sys_telemetry_exp.rs", "Write a Rust no_std System Health Score calculator (combines cpu_pct, mem_pct, temp_c into 0..=100 health score)."),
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
    os.makedirs(SUB_DIR, exist_ok=True)
    files = sorted(glob.glob(os.path.join(SUB_DIR, "*.rs")))
    mods = [os.path.splitext(os.path.basename(f))[0] for f in files if os.path.basename(f) != "mod.rs"]
    content = "".join(f"#[allow(dead_code)]\npub mod {m};\n" for m in mods)
    with open(os.path.join(SUB_DIR, "mod.rs"), "w", encoding="utf-8") as f:
        f.write(content)
    with open(MAIN_RS, "r", encoding="utf-8") as f:
        main_src = f.read()
    if "mod subsystems;" not in main_src:
        main_src = main_src.replace("mod drivers;", "mod drivers;\nmod subsystems;", 1)
        with open(MAIN_RS, "w", encoding="utf-8") as f:
            f.write(main_src)
    return len(mods)


def compile_and_self_fix(wave_name: str) -> bool:
    for attempt in range(1, 5):
        res = subprocess.run(
            ["cargo", "build", "--release", "--target", "x86_64-unknown-uefi"],
            cwd=ROOT, capture_output=True, text=True
        )
        if res.returncode == 0:
            log_md(f"**{wave_name}** BUILD PASSED (0 errors) on attempt {attempt}!")
            subprocess.run(["python", "make_disk.py"], cwd=ROOT, capture_output=True, text=True)
            return True
        err_text = res.stderr
        bad = set()
        for line in err_text.splitlines():
            if "src\\subsystems\\" in line:
                part = line.split("src\\subsystems\\")[1].split(":")[0].strip()
                if part.endswith(".rs"):
                    bad.add(part)
        if not bad:
            log_md(f"Build busy/external error on {wave_name}, retrying in 5s...")
            time.sleep(5)
            continue
        log_md(f"{wave_name} attempt {attempt} fixing {sorted(bad)} locally...")
        for bf in sorted(bad):
            path = os.path.join(SUB_DIR, bf)
            with open(path, "r", encoding="utf-8") as f:
                cur = f.read()
            fixed = ask_qwen(
                f"Fix all Rust no_std compiler errors in {bf}. Return ONLY the complete fixed Rust file.\n\n"
                f"Current code:\n{cur}\n\nCompiler error:\n{err_text[:2000]}"
            )
            with open(path, "w", encoding="utf-8") as f:
                f.write(fixed)
    # Quarantine any stubborn file so the OS always stays buildable!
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
                        log_md(f"Quarantined stubborn file `{part}` for review.")
        rebuild_sub_mod()
        subprocess.run(["cargo", "build", "--release", "--target", "x86_64-unknown-uefi"], cwd=ROOT, capture_output=True)
        subprocess.run(["python", "make_disk.py"], cwd=ROOT, capture_output=True)
    return False


def main():
    os.makedirs(SUB_DIR, exist_ok=True)
    with open(LOG_MD, "w", encoding="utf-8") as f:
        f.write("# AuroraOS Local Qwen 3-Hour Marathon Log\n\n")
    t0 = time.time()
    log_md(f"Started 8-wave autonomous marathon ({sum(len(w[1]) for w in WAVES)} modules) on local `{MODEL}`.")

    for w_idx, (w_name, tasks) in enumerate(WAVES, 1):
        wt = time.time()
        log_md(f"### Starting {w_name} ({len(tasks)} modules)...")
        for fname, prompt in tasks:
            out_path = os.path.join(SUB_DIR, fname)
            if os.path.exists(out_path):
                continue
            try:
                code = ask_qwen(prompt)
                with open(out_path, "w", encoding="utf-8") as f:
                    f.write(code)
            except Exception as e:
                log_md(f"Error generating {fname}: {e}")
        cnt = rebuild_sub_mod()
        compile_and_self_fix(w_name)
        log_md(f"Finished {w_name} in {time.time()-wt:.1f}s (subsystems={cnt}, total={206+cnt}).")

    # Phase 2: Quality & Documentation Enrichment Pass across generated subsystem modules (runs up to 2.5h total)
    log_md("### Phase 2: Local Qwen Quality Review & Unit-Helper Enrichment Pass")
    sub_files = sorted(glob.glob(os.path.join(SUB_DIR, "*.rs")))
    for path in sub_files:
        if os.path.basename(path) == "mod.rs":
            continue
        if time.time() - t0 > 9600:  # stop cleanly before 2h40m
            break
        try:
            with open(path, "r", encoding="utf-8") as f:
                cur = f.read()
            if len(cur) > 1800:
                continue
            enriched = ask_qwen(
                f"Review and improve this Rust no_std OS module ({os.path.basename(path)}). "
                "Add clean doc comments, edge-case bounds checks, and 2-3 useful helper methods while keeping all existing pub items intact. "
                "Return ONLY raw Rust no_std code.\n\n" + cur,
                max_tokens=1100,
            )
            with open(path, "w", encoding="utf-8") as f:
                f.write(enriched)
            chk = subprocess.run(
                ["cargo", "check", "--target", "x86_64-unknown-uefi"],
                cwd=ROOT, capture_output=True, text=True
            )
            if chk.returncode != 0:
                # Revert cleanly if enrichment broke compilation
                with open(path, "w", encoding="utf-8") as f:
                    f.write(cur)
            else:
                log_md(f"Enriched & verified `{os.path.basename(path)}` ({len(cur)}B -> {len(enriched)}B)")
        except Exception as e:
            log_md(f"Skip enrich {os.path.basename(path)}: {e}")

    subprocess.run(["cargo", "build", "--release", "--target", "x86_64-unknown-uefi"], cwd=ROOT, capture_output=True)
    subprocess.run(["python", "make_disk.py"], cwd=ROOT, capture_output=True)
    log_md(f"MARATHON COMPLETE in {(time.time()-t0)/60:.1f} minutes! Final VDI rebuilt.")


if __name__ == "__main__":
    main()

