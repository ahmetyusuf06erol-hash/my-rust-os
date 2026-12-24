import json
import os
import re
import time
import urllib.request

OLLAMA_URL = "http://127.0.0.1:11434/api/chat"
MODEL = "qwen2.5-coder:14b-instruct-q3_K_M"

TASKS = [
    {
        "name": "kernel_fb_rs",
        "output": os.path.join("src", "kernel", "fb.rs"),
        "prompt": (
            "Write a short, clean, zero-dependency `#![no_std]` Rust module for `src/kernel/fb.rs` (no `std`, use `core` only). "
            "Define `pub struct Framebuffer { pub base: *mut u32, pub width: usize, pub height: usize, pub stride: usize }` with methods: "
            "`pub fn put_pixel(&mut self, x: usize, y: usize, color: u32)`, "
            "`pub fn blend_pixel(&mut self, x: usize, y: usize, color: u32, alpha: u8)` (alpha-blends RGB over existing pixel in memory for frosted glass), and "
            "`pub fn fill_rect(&mut self, x: usize, y: usize, w: usize, h: usize, color: u32, alpha: u8)`. "
            "Return ONLY Rust code inside a single ```rust code block with no explanations."
        ),
    },
    {
        "name": "kernel_memory_rs",
        "output": os.path.join("src", "kernel", "memory.rs"),
        "prompt": (
            "Write a short, clean, zero-dependency `no_std` Rust module for `src/kernel/memory.rs` (use `core` only, no `std`). "
            "Implement `pub struct BumpAllocator` using `core::sync::atomic::{AtomicUsize, Ordering}` over a `const HEAP_SIZE: usize = 1024 * 64` static byte array buffer. "
            "Expose `pub const fn new() -> Self` and `pub fn alloc(&self, size: usize, align: usize) -> Option<*mut u8>` with proper alignment rounding and bounds check. "
            "Return ONLY Rust code inside a single ```rust code block with no explanations."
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
    report = {"model": MODEL, "tasks": []}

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

    with open(os.path.join("workers", "kernel_report.json"), "w", encoding="utf-8") as f:
        json.dump(report, f, indent=2, ensure_ascii=False)


if __name__ == "__main__":
    main()

