use core::hash::{Hash, Hasher};
use core::sync::atomic::{AtomicUsize, Ordering};

/// Represents a hash for a page.
pub struct PageHash(u64);

impl Hash for PageHash {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl PartialEq for PageHash {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

/// Represents a reference count for a page.
pub struct RefCnt(AtomicUsize);

impl RefCnt {
    /// Creates a new reference count with an initial value of 1.
    pub fn new() -> Self {
        RefCnt(AtomicUsize::new(1))
    }

    /// Increments the reference count and returns the new value.
    pub fn inc(&self) -> usize {
        self.0.fetch_add(1, Ordering::Relaxed) + 1
    }

    /// Decrements the reference count and returns the new value.
    pub fn dec(&self) -> usize {
        self.0.fetch_sub(1, Ordering::Relaxed) - 1
    }
}

/// Represents a page with a hash, reference count, and data.
pub struct Page {
    hash: PageHash,
    ref_cnt: RefCnt,
    data: [u8; 4096],
}

/// Represents a kernel same-page merging (KSM) module.
pub struct KSM {
    pages: [Option<&'static Page>; 16],
}

impl KSM {
    /// Creates a new KSM module with an empty page table.
    pub fn new() -> Self {
        KSM { pages: [None; 16] }
    }

    /// Registers a page with the KSM module.
    /// Returns the existing page if the hash already exists.
    pub fn register(&mut self, page: &'static Page) -> Option<&'static Page> {
        let hash = &page.hash;
        let idx = hash.0 as usize % 16;
        if let Some(existing) = &self.pages[idx] {
            if existing.hash == *hash {
                existing.ref_cnt.inc();
                return None;
            }
        }
        self.pages[idx] = Some(page);
        None
    }

    /// Returns the number of shared pages in the KSM module.
    pub fn shared_pages(&self) -> usize {
        self.pages.iter().filter(|p| p.is_some()).count()
    }
}
