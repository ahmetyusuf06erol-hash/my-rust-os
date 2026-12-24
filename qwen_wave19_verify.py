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
    "You are a Rust no_std x86_64 OS engineer. "
    "Return ONLY raw Rust code (no markdown fences, no explanations, no std, no alloc, no inline asm). "
    "Use core:: only. 0 warnings, 0 errors."
)

TASKS = [
    ("ai_agent_bus.rs", "Write a Rust no_std Local AI Agent Message Bus (16 queued messages with sender_id, target_id, op_code, payload_u64, send, recv_for)."),
    ("ai_prompt_budget.rs", "Write a Rust no_std Context Window Token Budget manager (max_tokens, used_tokens, reserve, remaining, utilization_pct)."),
    ("ai_model_reg.rs", "Write a Rust no_std Local Model Registry (8 slots with id, params_m, quant_bits, loaded, register/mark_loaded/count_loaded)."),
    ("win32_comctl.rs", "Write a Rust no_std Win32 Common Controls (ProgressBar & TabControl) state helpers (progress_pct, tab_select)."),
    ("win32_shlwapi.rs", "Write a Rust no_std Win32 Shlwapi path helpers (has_extension_ci, strip_leading_slashes)."),
    ("win32_psapi.rs", "Write a Rust no_std Win32 PSAPI Process Memory Counters struct (working_set_kb, peak_ws_kb, pagefile_kb, update_ws)."),
    ("win32_dbghelp.rs", "Write a Rust no_std Stack Frame Walk descriptor (ip, sp, bp, frame_idx, is_canonical_va)."),
    ("game_dlss_upscale.rs", "Write a Rust no_std Render Resolution Upscaler calculator (Quality=67%, Balanced=58%, Performance=50%, render_dims(out_w, out_h))."),
    ("game_anticheat_att.rs", "Write a Rust no_std Open Platform Integrity Attestation state (secure_boot, tpm_present, iommu_active, kernel_signed, integrity_score)."),
    ("desk_hotcorner.rs", "Write a Rust no_std macOS/Linux Hot Corner detector (TopLeft, TopRight, BottomLeft, BottomRight, None from mx, my, sw, sh)."),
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
        "options": {"num_predict": 650, "temperature": 0.12},
        "messages": [{"role": "system", "content": SYS}, {"role": "user", "content": p}],
    }).encode("utf-8")
    req = urllib.request.Request(OLLAMA_URL, data=payload, headers={"Content-Type": "application/json"}, method="POST")
    with urllib.request.urlopen(req, timeout=120) as resp:
        return strip_fences(json.loads(resp.read().decode("utf-8"))["message"]["content"])


def main():
    t0 = time.time()
    ok_cnt = 0
    print(f"[Qwen Wave 19] Generating {len(TASKS)} AI-Agent/Win32/Gaming modules...", flush=True)
    for idx, (fname, prompt) in enumerate(TASKS, 1):
        p = os.path.join(SUB_DIR, fname)
        code = ask_qwen(prompt)
        with open(p, "w", encoding="utf-8") as f:
            f.write(code)
        print(f"  [{idx:02d}/{len(TASKS)}] {fname} ({len(code)}B)", flush=True)
        ok_cnt += 1
    print(f"[Qwen Wave 19] Generated {ok_cnt} files in {time.time()-t0:.1f}s!", flush=True)


if __name__ == "__main__":
    main()

