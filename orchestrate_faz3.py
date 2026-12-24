import json
import os
import re
import time
import urllib.request

OLLAMA_URL = "http://127.0.0.1:11434/api/chat"
MODEL = "qwen2.5-coder:14b-instruct-q3_K_M"

TASKS = [
    {
        "name": "kernel_serial_rs",
        "output": os.path.join("src", "kernel", "serial.rs"),
        "prompt": (
            "Write a short, clean `no_std` Rust x86_64 COM1 serial port driver for `src/kernel/serial.rs` "
            "using `core::arch::asm` (`in al, dx` and `out dx, al`). "
            "Base port `const COM1: u16 = 0x3F8`. "
            "Expose `pub fn init()`, `pub fn write_byte(b: u8)`, and `pub fn write_str(s: &str)`. "
            "Wait for Line Status Register bit 5 (`0x20`) at `COM1 + 5` with a bounded spin loop so it never hangs if COM1 is absent. "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "kernel_cpu_rs",
        "output": os.path.join("src", "kernel", "cpu.rs"),
        "prompt": (
            "Write a short, clean `no_std` Rust x86_64 CPU info module for `src/kernel/cpu.rs` using `core::arch::asm`. "
            "Expose `pub fn read_tsc() -> u64` (using `rdtsc`), "
            "`pub fn read_cr0() -> u64` and `pub fn read_cr3() -> u64`, "
            "and `pub fn vendor_string() -> [u8; 12]` using `cpuid` with eax=0 (remember on x86_64 LLVM reserves `rbx`, so save/restore rbx via `xchg` or `mov` to another reg!). "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
]


def strip_fences(text: str) -> str:
    m = re.search(r"```(?:rust|rs)?\s*\n(.*?)```", text, re.S | re.I)
    if m:
        return m.group(1).strip() + "\n"
    return text.strip() + "\n"


def call_ollama(prompt: str) -> str:
    payload = json.dumps(
        {
            "model": MODEL,
            "stream": False,
            "options": {"temperature": 0.2, "num_predict": 650},
            "messages": [{"role": "user", "content": prompt}],
        }
    ).encode("utf-8")
    req = urllib.request.Request(
        OLLAMA_URL,
        data=payload,
        headers={"Content-Type": "application/json"},
    )
    with urllib.request.urlopen(req, timeout=90) as resp:
        data = json.loads(resp.read().decode("utf-8"))
    return data.get("message", {}).get("content", "")


def main() -> None:
    os.makedirs(os.path.join("src", "kernel"), exist_ok=True)
    os.makedirs("workers", exist_ok=True)
    report = {"model": MODEL, "milestone": "faz3_core_kernel", "tasks": []}

    for task in TASKS:
        t0 = time.time()
        entry = {"name": task["name"], "output": task["output"], "ok": False}
        try:
            raw = call_ollama(task["prompt"])
            code = strip_fences(raw)
            with open(task["output"], "w", encoding="utf-8") as f:
                f.write(code)
            entry["ok"] = True
            entry["bytes"] = len(code.encode("utf-8"))
            entry["lines"] = len(code.splitlines())
        except Exception as exc:
            entry["error"] = str(exc)
        entry["elapsed_sec"] = round(time.time() - t0, 2)
        report["tasks"].append(entry)
        print(f"[{task['name']}] ok={entry['ok']} elapsed={entry['elapsed_sec']}s bytes={entry.get('bytes', 0)}", flush=True)

    with open(os.path.join("workers", "faz3_report.json"), "w", encoding="utf-8") as f:
        json.dump(report, f, indent=2, ensure_ascii=False)


if __name__ == "__main__":
    main()

