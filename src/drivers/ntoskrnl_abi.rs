#![allow(dead_code)]
#[derive(Copy, Clone)]
pub struct NtExport {
    pub dll: &'static str,
    pub name: &'static str,
    pub stub_id: u32,
}

pub const NT_EXPORTS: [NtExport; 12] = [
    NtExport { dll: "ntoskrnl.exe", name: "IoCreateDevice", stub_id: 1 },
    NtExport { dll: "ntoskrnl.exe", name: "IoDeleteDevice", stub_id: 2 },
    NtExport { dll: "ntoskrnl.exe", name: "IoCreateSymbolicLink", stub_id: 3 },
    NtExport { dll: "ntoskrnl.exe", name: "IofCompleteRequest", stub_id: 4 },
    NtExport { dll: "ntoskrnl.exe", name: "ExAllocatePoolWithTag", stub_id: 5 },
    NtExport { dll: "ntoskrnl.exe", name: "ExFreePoolWithTag", stub_id: 6 },
    NtExport { dll: "ntoskrnl.exe", name: "MmMapIoSpace", stub_id: 7 },
    NtExport { dll: "ntoskrnl.exe", name: "KeInitializeSpinLock", stub_id: 8 },
    NtExport { dll: "ntoskrnl.exe", name: "RtlInitUnicodeString", stub_id: 9 },
    NtExport { dll: "ntoskrnl.exe", name: "DbgPrint", stub_id: 10 },
    NtExport { dll: "hal.dll", name: "HalGetBusDataByOffset", stub_id: 11 },
    NtExport { dll: "hal.dll", name: "KeStallExecutionProcessor", stub_id: 12 },
];

pub fn resolve_nt_export(sym: &str) -> Option<&'static NtExport> {
    NT_EXPORTS.iter().find(|e| e.name.eq_ignore_ascii_case(sym))
}
