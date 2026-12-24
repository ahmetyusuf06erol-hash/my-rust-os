import json
import os
import re
import time
import urllib.request

OLLAMA_URL = "http://127.0.0.1:11434/api/chat"
MODEL = "qwen2.5-coder:14b-instruct-q3_K_M"

TASKS = [
    {
        "name": "kernel_pe_loader_rs",
        "output": os.path.join("src", "kernel", "pe_loader.rs"),
        "prompt": (
            "Write a clean, zero-dependency `no_std` Rust module for `src/kernel/pe_loader.rs` (core only, no std). "
            "Define `#[derive(Copy, Clone)] pub struct PeSection { pub name: [u8; 8], pub virtual_size: u32, pub virtual_address: u32, pub raw_size: u32, pub raw_ptr: u32 }`, "
            "`pub struct PeLoadedImage { pub section_count: usize, pub sections: [PeSection; 8], pub entry_rva: u32, pub image_base: u64, pub is_64bit: bool }`, "
            "and `pub fn parse_sections(bytes: &[u8]) -> Result<PeLoadedImage, &'static str>`. "
            "Validate MZ, read e_lfanew at 0x3C, validate PE\\0\\0, read NumberOfSections at pe+6, SizeOfOptionalHeader at pe+20, "
            "Optional Header magic at pe+24 (0x10B/0x20B), EntryPoint at pe+40, ImageBase (u32 at pe+52 for PE32, u64 at pe+48 for PE32+), "
            "then loop over up to 8 IMAGE_SECTION_HEADER entries (40 bytes each) starting at `pe + 24 + size_of_opt_hdr` with safe bounds checks. "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "kernel_mouse_rs",
        "output": os.path.join("src", "kernel", "mouse.rs"),
        "prompt": (
            "Write a clean, zero-dependency `no_std` Rust module for `src/kernel/mouse.rs` (core only, no std). "
            "Import `use crate::kernel::fb::Framebuffer;`. "
            "Define `pub struct MouseState { pub x: usize, pub y: usize, pub left_down: bool, pub right_down: bool }` "
            "with `pub const fn new(x: usize, y: usize) -> Self`, "
            "`pub fn move_by(&mut self, dx: i32, dy: i32, max_w: usize, max_h: usize)`, "
            "`pub fn set_abs(&mut self, x: usize, y: usize, max_w: usize, max_h: usize)`, "
            "and `pub fn draw_cursor(&self, fb: &mut Framebuffer)` that draws a crisp 10x14 pointer arrow (black 0x000000 outline, white 0xFFFFFF fill) at (self.x, self.y). "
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
            "options": {"temperature": 0.2, "num_predict": 700},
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
    report = {"model": MODEL, "milestone": "faz2_mouse_pe_loader", "tasks": []}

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

    with open(os.path.join("workers", "faz2_report.json"), "w", encoding="utf-8") as f:
        json.dump(report, f, indent=2, ensure_ascii=False)


if __name__ == "__main__":
    main()

