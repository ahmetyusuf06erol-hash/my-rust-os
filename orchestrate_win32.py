import json
import os
import re
import time
import urllib.request

OLLAMA_URL = "http://127.0.0.1:11434/api/chat"
MODEL = "qwen2.5-coder:14b-instruct-q3_K_M"

TASKS = [
    {
        "name": "kernel_pe_rs",
        "output": os.path.join("src", "kernel", "pe.rs"),
        "prompt": (
            "Write a clean, zero-dependency `no_std` Rust module for `src/kernel/pe.rs` (core only, no std). "
            "Implement a Windows PE32 (32-bit, magic 0x10B) and PE32+ (64-bit, magic 0x20B) header parser: "
            "`#[derive(Copy, Clone, PartialEq, Eq)] pub enum PeArch { X86, X64 }`, "
            "`#[derive(Copy, Clone)] pub struct PeInfo { pub arch: PeArch, pub machine: u16, pub sections: u16, pub entry_point: u32, pub image_base: u64, pub subsystem: u16 }`, "
            "and `pub fn parse_pe(bytes: &[u8]) -> Result<PeInfo, &'static str>`. "
            "Validate MZ (0x4D 0x5A), read e_lfanew at offset 0x3C, validate PE\\0\\0 signature, read COFF machine & NumberOfSections, "
            "read Optional Header magic (0x10B/0x20B), AddressOfEntryPoint, ImageBase (u32 for PE32, u64 for PE32+), and Subsystem. "
            "Use safe bounds checks with `from_le_bytes` so invalid input never panics. "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "kernel_win32_rs",
        "output": os.path.join("src", "kernel", "win32.rs"),
        "prompt": (
            "Write a clean, zero-dependency `no_std` Rust module for `src/kernel/win32.rs` (core only, no std). "
            "Define `pub enum Win32Subsystem { Console, Gui, Unknown }`, "
            "`pub fn subsystem_from_code(code: u16) -> Win32Subsystem` (2=Gui, 3=Console), "
            "`pub fn resolve_import(dll: &str, func: &str) -> Option<&'static str>` handling case-insensitive ASCII names for "
            "`kernel32.dll` (`GetStdHandle`, `WriteConsoleA`, `ExitProcess`, `VirtualAlloc`, `GetTickCount64`) and "
            "`user32.dll` (`MessageBoxA`, `CreateWindowExA`), returning a short status description string. "
            "Also provide two minimal valid embedded byte arrays `pub const SAMPLE_PE32: [u8; 256]` and `pub const SAMPLE_PE64: [u8; 256]` "
            "with MZ, e_lfanew=0x40, PE\\0\\0, COFF header, and Optional Header (0x10B / 0x20B). "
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
    report = {"model": MODEL, "milestone": "faz1_win32_pe", "tasks": []}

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

    with open(os.path.join("workers", "win32_report.json"), "w", encoding="utf-8") as f:
        json.dump(report, f, indent=2, ensure_ascii=False)


if __name__ == "__main__":
    main()

