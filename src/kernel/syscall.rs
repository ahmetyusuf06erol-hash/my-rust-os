pub type NtStatus = i32;

pub const STATUS_SUCCESS: NtStatus = 0;
pub const STATUS_NOT_IMPLEMENTED: NtStatus = -1073741822;

#[repr(u32)]
#[derive(Copy, Clone)]
pub enum SyscallId {
    NtWriteFile = 0x08,
    NtAllocateVirtualMemory = 0x18,
    NtTerminateProcess = 0x2C,
    NtQuerySystemTime = 0x5A,
}

pub fn dispatch_syscall(num: u32, _arg0: u64, _arg1: u64) -> NtStatus {
    match num {
        x if x == SyscallId::NtWriteFile as u32 => {
            // Implement NtWriteFile syscall
            // ...
            STATUS_SUCCESS
        }
        x if x == SyscallId::NtAllocateVirtualMemory as u32 => {
            // Implement NtAllocateVirtualMemory syscall
            // ...
            STATUS_SUCCESS
        }
        x if x == SyscallId::NtTerminateProcess as u32 => {
            // Implement NtTerminateProcess syscall
            // ...
            STATUS_SUCCESS
        }
        x if x == SyscallId::NtQuerySystemTime as u32 => {
            // Implement NtQuerySystemTime syscall
            // ...
            STATUS_SUCCESS
        }
        _ => STATUS_NOT_IMPLEMENTED,
    }
}
