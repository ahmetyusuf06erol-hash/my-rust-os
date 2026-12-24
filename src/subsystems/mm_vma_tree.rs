use core::ops::Range;

#[derive(Copy, Clone)]
struct VMA {
    start: usize,
    end: usize,
    flags: u32,
}

struct VMARangeTable {
    vmas: [Option<VMA>; 16],
}

impl VMARangeTable {
    /// Creates a new, empty VMARangeTable.
    pub const fn new() -> Self {
        VMARangeTable {
            vmas: [None; 16],
        }
    }

    /// Inserts a new VMA into the table. Returns an error if the table is full.
    pub fn insert(&mut self, vma: VMA) -> Result<(), &'static str> {
        for entry in self.vmas.iter_mut() {
            if entry.is_none() {
                *entry = Some(vma);
                return Ok(());
            }
        }
        Err("VMA table full")
    }

    /// Finds the VMA that contains the given address. Returns None if no VMA contains the address.
    pub fn find_vma(&self, addr: usize) -> Option<&VMA> {
        for vma in &self.vmas {
            if let Some(vma) = vma {
                if addr >= vma.start && addr < vma.end {
                    return Some(vma);
                }
            }
        }
        None
    }

    /// Checks if the table is full.
    pub fn is_full(&self) -> bool {
        self.vmas.iter().all(|entry| entry.is_some())
    }

    /// Finds the first available slot in the table.
    pub fn find_available_slot(&self) -> Option<usize> {
        self.vmas.iter().position(|entry| entry.is_none())
    }
}
