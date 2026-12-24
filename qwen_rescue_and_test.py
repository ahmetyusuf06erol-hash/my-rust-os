import glob
import json
import os
import re
import subprocess
import time
import urllib.request

OLLAMA_URL = "http://127.0.0.1:11434/api/chat"
MODEL = "qwen2.5-coder:14b-instruct-q3_K_M"
ROOT = r"C:\Users\Ahmet\.gemini\antigravity\scratch\my-rust-os"
SUB_DIR = os.path.join(ROOT, "src", "subsystems")
LOG_MD = os.path.join(ROOT, "MARATHON_LOG.md")

SYS = (
    "You are a senior Rust no_std x86_64 OS engineer. "
    "Return ONLY raw Rust code (no markdown fences, no explanations, no std, no alloc, no inline asm). "
    "Use core:: only. Must compile cleanly in Rust 2021 no_std with zero errors and zero warnings."
)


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


def ask_qwen(prompt: str, max_tokens: int = 900) -> str:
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


def parse_error_files(stderr: str) -> dict:
    """Extract ONLY files with actual compiler errors (never warnings!)."""
    errors_by_file = {}
    in_error = False
    cur_err_lines = []
    for line in stderr.splitlines():
        if line.startswith("error"):
            in_error = True
            cur_err_lines = [line]
        elif line.startswith("warning"):
            in_error = False
            cur_err_lines = []
        elif in_error:
            cur_err_lines.append(line)
            m = re.search(r"src\\subsystems\\([a-zA-Z0-9_]+\.rs):", line)
            if m:
                fname = m.group(1)
                errors_by_file.setdefault(fname, []).append("\n".join(cur_err_lines[-4:]))
    return errors_by_file


def main():
    t0 = time.time()
    # 1. Restore all quarantined files (most were healthy files hit by warning-line regex!)
    restored = 0
    for q in glob.glob(os.path.join(SUB_DIR, "*.rs.quarantine")):
        dst = q[:-len(".quarantine")]
        if not os.path.exists(dst):
            os.rename(q, dst)
            restored += 1
        else:
            os.remove(q)
    cnt = rebuild_sub_mod()
    log_md(f"## Rescue & Verification Pass: Restored {restored} files -> {cnt} subsystem modules ({206+cnt} total!).")

    # 2. Iteratively fix ONLY real error files with local Qwen (up to 6 rounds)
    for rnd in range(1, 7):
        res = subprocess.run(
            ["cargo", "build", "--release", "--target", "x86_64-unknown-uefi"],
            cwd=ROOT, capture_output=True, text=True
        )
        if res.returncode == 0:
            log_md(f"**ALL {206+cnt} MODULES COMPILED WITH 0 ERRORS on rescue round {rnd}!**")
            vdi = subprocess.run(["python", "make_disk.py"], cwd=ROOT, capture_output=True, text=True)
            log_md(f"VDI Rebuilt: `{vdi.stdout.strip()}`")
            break
        err_map = parse_error_files(res.stderr)
        if not err_map:
            log_md("No subsystem errors found; check stderr manually.")
            break
        log_md(f"Round {rnd}: Fixing {len(err_map)} real error file(s): {sorted(err_map.keys())}")
        for bf, errs in sorted(err_map.items()):
            path = os.path.join(SUB_DIR, bf)
            with open(path, "r", encoding="utf-8") as f:
                cur = f.read()
            err_snip = "\n".join(errs)[:1500]
            fixed = ask_qwen(
                f"Fix ONLY the Rust no_std compiler errors in {bf}. Keep it clean, concise (25-60 lines), pure core::.\n"
                f"Return ONLY raw Rust code.\n\nCurrent:\n{cur}\n\nErrors:\n{err_snip}"
            )
            with open(path, "w", encoding="utf-8") as f:
                f.write(fixed)
    else:
        # Quarantine ONLY truly unfixable error files
        res = subprocess.run(
            ["cargo", "build", "--release", "--target", "x86_64-unknown-uefi"],
            cwd=ROOT, capture_output=True, text=True
        )
        err_map = parse_error_files(res.stderr)
        for bf in sorted(err_map.keys()):
            p = os.path.join(SUB_DIR, bf)
            if os.path.exists(p):
                os.rename(p, p + ".quarantine")
                log_md(f"Truly quarantined `{bf}` after 6 rounds.")
        cnt = rebuild_sub_mod()
        res2 = subprocess.run(["cargo", "build", "--release", "--target", "x86_64-unknown-uefi"], cwd=ROOT, capture_output=True, text=True)
        if res2.returncode == 0:
            subprocess.run(["python", "make_disk.py"], cwd=ROOT, capture_output=True, text=True)
            log_md(f"Final clean build succeeded with {206+cnt} total modules & VDI rebuilt!")

    log_md(f"Rescue pass finished in {time.time()-t0:.1f}s.")


if __name__ == "__main__":
    main()

