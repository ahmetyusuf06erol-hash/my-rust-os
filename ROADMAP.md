# AuroraOS Master Roadmap (Post-Wakeup Plan)

## 1. Windows App & Game Compatibility Layer (Chrome / Steam / Win32-Win64)
- **Win32/Win64 + WoW64 PE Loader**: Full PE32+/PE32 import/export/reloc, TLS callbacks, SEH, `ntdll`, `kernel32`, `user32`, `gdi32`, `advapi32`, `ole32`, `ws2_32`, `winhttp`, `bcrypt`.
- **Chromium / Electron Support**: Job Objects, AppContainer Sandbox, Shared Memory Sections (`CreateFileMapping`), Multi-process IPC Named Pipes, Skia/ANGLE/Direct2D/D3D11 surface pipeline.
- **Steam / PC Gaming Layer**: Direct3D 11/12 & Vulkan ICD, DXGI SwapChain + VRR, XInput/HID Gamepad, WASAPI/DirectSound audio, WinSock2/TLS 1.3 networking, shader cache.
- **Kernel Driver / Anti-Cheat Reality Note**: WDM/KMDF `.sys` + TPM 2.0 + Secure Boot + IOMMU interfaces will be modeled cleanly; note that proprietary ring-0 anti-cheats (e.g., Riot Vanguard for Valorant) cryptographically require official signed Microsoft Windows kernels.

## 2. Native AI Agent & Local Inference Runtime Layer
- **GPU Compute & Acceleration**: Vulkan Compute / CUDA-ROCm-style command submission queues, VRAM slab allocator, FP16/BF16/INT4 tensor buffer descriptors.
- **AI Runtime & Sandboxing**: Local model loader (GGUF/ONNX header & tensor mmap), HTTP/JSON/WebSocket/MCP local IPC bus, capability-based Agent Sandbox (filesystem/network/process permissions), async I/O rings.

## 3. AuroraOS Hybrid Desktop (Bare-Metal UEFI)
- Live interactive Desktop Apps wired into `desktop_compositor.rs` (Terminal, File Explorer, Calculator, Notepad, Task Manager, PCIe/GPU Inspector, Settings, Spotlight Search).
- Smooth Double-Buffered Dark / Light / Glass compositor with real mouse drag/resize/snap.
