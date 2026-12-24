// Host-side automated unit verification for AuroraOS core modules
// Run with: rustc --test verify_core_tests.rs -o verify_core_tests.exe && ./verify_core_tests.exe

#[path = "src/userspace/app_calc.rs"]
mod app_calc;
#[path = "src/userspace/app_taskmgr.rs"]
mod app_taskmgr;
#[path = "src/userspace/app_term_exec.rs"]
mod app_term_exec;
#[path = "src/userspace/app_notes_ui.rs"]
mod app_notes_ui;
#[path = "src/drivers/gpu_vendor.rs"]
mod gpu_vendor;
#[path = "src/drivers/gpu_nvidia.rs"]
mod gpu_nvidia;
#[path = "src/drivers/gpu_amd.rs"]
mod gpu_amd;
#[path = "src/kernel/wow64_exec.rs"]
mod wow64_exec;

#[test]
fn test_calculator_ops() {
    let mut c = app_calc::Calculator::new();
    c.push_digit(1);
    c.push_digit(2);
    c.set_op(app_calc::CalcOp::Add);
    c.push_digit(3);
    c.push_digit(0);
    assert_eq!(c.eval(), 42);
    c.set_op(app_calc::CalcOp::Mul);
    c.push_digit(2);
    assert_eq!(c.eval(), 84);
}

#[test]
fn test_task_manager() {
    let mut tm = app_taskmgr::TaskManager::new();
    assert!(tm.add_task(100, 5, 2048));
    assert!(tm.add_task(200, 3, 1024));
    assert_eq!(tm.total_mem_kb(), 3072);
    assert!(tm.kill_pid(100));
    assert_eq!(tm.total_mem_kb(), 1024);
}

#[test]
fn test_gpu_vendor_and_arch() {
    assert!(gpu_vendor::classify_gpu(0x10DE) == gpu_vendor::GpuVendor::Nvidia);
    assert!(gpu_vendor::classify_gpu(0x1002) == gpu_vendor::GpuVendor::Amd);
    assert!(gpu_nvidia::decode_nv_arch(0x2489) == gpu_nvidia::NvArch::Ampere); // RTX 3060 Ti
    assert!(gpu_amd::decode_amd_arch(0x744C) == gpu_amd::AmdArch::Rdna3);
}

#[test]
fn test_desk_term_and_notes_no_panic() {
    let mut t = app_term_exec::DeskTerm::new();
    t.push_line("short");
    t.push_line("a very long line that definitely exceeds forty eight bytes in length!");
    assert_eq!(t.hist_str(4), "short");
    assert_eq!(t.hist_str(5).len(), 48);
    let mut n = app_notes_ui::MultiNotes::new();
    for &b in b"AuroraOS Notes OK" {
        n.push_char(b);
    }
    assert_eq!(n.line_str(0), "AuroraOS Notes OK");
}
