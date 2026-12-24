import json
import os
import re
import time
import urllib.request

OLLAMA_URL = "http://127.0.0.1:11434/api/chat"
MODEL = "qwen2.5-coder:14b-instruct-q3_K_M"

TASKS = [
    {
        "name": "kernel_gdt_rs",
        "output": os.path.join("src", "kernel", "gdt.rs"),
        "prompt": (
            "Write a clean `no_std` Rust x86_64 GDT module `src/kernel/gdt.rs` (core only). "
            "Define `#[repr(C, packed)] pub struct Gdtr { pub limit: u16, pub base: u64 }`, "
            "segment selector constants (`KERNEL_CS=0x08`, `KERNEL_DS=0x10`, `USER32_CS=0x1B`, `USER_DS=0x23`, `USER64_CS=0x2B`), "
            "and a `pub struct GdtTable { pub entries: [u64; 6] }` with `pub const fn default_aurora()` encoding valid x86_64 64-bit & 32-bit compatibility descriptors. "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "kernel_idt_rs",
        "output": os.path.join("src", "kernel", "idt.rs"),
        "prompt": (
            "Write a clean `no_std` Rust x86_64 IDT module `src/kernel/idt.rs` (core only). "
            "Define `#[repr(C)] #[derive(Copy, Clone)] pub struct IdtEntry { pub offset_low: u16, pub selector: u16, pub ist: u8, pub type_attr: u8, pub offset_mid: u16, pub offset_high: u32, pub zero: u32 }`, "
            "`#[repr(C, packed)] pub struct Idtr { pub limit: u16, pub base: u64 }`, "
            "and `pub struct IdtTable { pub entries: [IdtEntry; 256] }` with `pub const fn new()` and `pub fn set_handler(&mut self, vec: u8, addr: u64, selector: u16)`. "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "kernel_paging_rs",
        "output": os.path.join("src", "kernel", "paging.rs"),
        "prompt": (
            "Write a clean `no_std` Rust x86_64 4-level paging module `src/kernel/paging.rs` (core only). "
            "Define bitflag constants `PRESENT = 1`, `WRITABLE = 2`, `USER = 4`, `NO_EXECUTE = 1 << 63`, "
            "`#[repr(transparent)] #[derive(Copy, Clone)] pub struct PageTableEntry(pub u64)` with `new(phys: u64, flags: u64)`, `addr(&self) -> u64`, `is_present(&self) -> bool`, "
            "and `pub const fn vaddr_indices(vaddr: u64) -> (usize, usize, usize, usize)` returning `(pml4, pdpt, pd, pt)` 9-bit indices. "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "kernel_syscall_rs",
        "output": os.path.join("src", "kernel", "syscall.rs"),
        "prompt": (
            "Write a clean `no_std` Rust NT/Win32 syscall table module `src/kernel/syscall.rs` (core only). "
            "Define `pub type NtStatus = i32`, constants `STATUS_SUCCESS: NtStatus = 0`, `STATUS_NOT_IMPLEMENTED: NtStatus = -1073741822`, "
            "`#[repr(u32)] #[derive(Copy, Clone)] pub enum SyscallId { NtWriteFile = 0x08, NtAllocateVirtualMemory = 0x18, NtTerminateProcess = 0x2C, NtQuerySystemTime = 0x5A }`, "
            "and `pub fn dispatch_syscall(num: u32, arg0: u64, arg1: u64) -> NtStatus`. "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "kernel_scheduler_rs",
        "output": os.path.join("src", "kernel", "scheduler.rs"),
        "prompt": (
            "Write a clean `no_std` Rust process/thread table module `src/kernel/scheduler.rs` (core only). "
            "Define `#[derive(Copy, Clone, PartialEq, Eq)] pub enum ProcState { Empty, Ready, Running, Terminated }`, "
            "`#[derive(Copy, Clone)] pub struct Process { pub pid: u32, pub state: ProcState, pub entry: u64, pub is_64bit: bool, pub name: [u8; 16] }`, "
            "and `pub struct ProcessTable { pub procs: [Process; 16], pub next_pid: u32 }` with `pub const fn new()`, "
            "`pub fn spawn(&mut self, name: &str, entry: u64, is_64bit: bool) -> Option<u32>`, and `pub fn active_count(&self) -> usize`. "
            "Return ONLY raw Rust code inside a single ```rust code block."
        ),
    },
    {
        "name": "kernel_vfs_rs",
        "output": os.path.join("src", "kernel", "vfs.rs"),
        "prompt": (
            "Write a clean `no_std` Rust Virtual File System mount table `src/kernel/vfs.rs` (core only). "
            "Define `#[derive(Copy, Clone, PartialEq, Eq)] pub enum FsType { Fat32, RamFs }`, "
            "`#[derive(Copy, Clone)] pub struct MountPoint { pub drive: u8, pub fs_type: FsType, pub label: [u8; 12] }`, "
            "and `pub struct VfsTable { pub mounts: [Option<MountPoint>; 8] }` with `pub const fn default_mounts()` mounting `'C'` as Fat32 `\"AURORAOS\"` and `'Z'` as RamFs `\"RAMDISK\"`, "
            "plus `pub fn resolve_drive(&self, path: &str) -> Option<&MountPoint>`. "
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
    report = {"model": MODEL, "milestone": "faz4_6module_sprint", "tasks": []}
    total_t0 = time.time()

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

    report["total_elapsed_sec"] = round(time.time() - total_t0, 2)
    with open(os.path.join("workers", "faz4_report.json"), "w", encoding="utf-8") as f:
        json.dump(report, f, indent=2, ensure_ascii=False)
    print(f"ALL DONE in {report['total_elapsed_sec']}s", flush=True)


if __name__ == "__main__":
    main()

