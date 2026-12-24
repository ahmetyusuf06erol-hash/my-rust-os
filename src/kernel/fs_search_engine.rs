#![allow(dead_code)]
// Instant Case-Insensitive File, ReactOS .SYS Driver, .DLL, .EXE, .WAV & PCI Search Indexer

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum SearchKind {
    ExeApp,
    SysDriver,
    DllLib,
    WavMedia,
    Folder,
    Other,
}

#[derive(Copy, Clone)]
pub struct SearchItem {
    pub valid: bool,
    pub kind: SearchKind,
    pub disk_idx: u8,
    pub size_bytes: u64,
    pub name: [u8; 24],
    pub name_len: usize,
    pub path: [u8; 48],
    pub path_len: usize,
}

impl SearchItem {
    pub const fn empty() -> Self {
        Self {
            valid: false,
            kind: SearchKind::Other,
            disk_idx: 0,
            size_bytes: 0,
            name: [0u8; 24],
            name_len: 0,
            path: [0u8; 48],
            path_len: 0,
        }
    }
    pub fn name_str(&self) -> &str {
        core::str::from_utf8(&self.name[..self.name_len]).unwrap_or("")
    }
    pub fn path_str(&self) -> &str {
        core::str::from_utf8(&self.path[..self.path_len]).unwrap_or("")
    }
}

pub struct SearchIndex {
    pub items: [SearchItem; 72],
    pub count: usize,
}

fn to_low(b: u8) -> u8 {
    if b >= b'A' && b <= b'Z' { b + 32 } else { b }
}

fn contains_ci(hay: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() {
        return true;
    }
    if needle.len() > hay.len() {
        return false;
    }
    let end = hay.len() - needle.len();
    for i in 0..=end {
        let mut ok = true;
        for j in 0..needle.len() {
            if to_low(hay[i + j]) != to_low(needle[j]) {
                ok = false;
                break;
            }
        }
        if ok {
            return true;
        }
    }
    false
}

impl SearchIndex {
    pub const fn new() -> Self {
        Self {
            items: [SearchItem::empty(); 72],
            count: 0,
        }
    }
    pub fn clear(&mut self) {
        self.count = 0;
    }
    pub fn classify_ext(name: &str, is_dir: bool) -> SearchKind {
        if is_dir {
            return SearchKind::Folder;
        }
        let b = name.as_bytes();
        if b.len() >= 4 {
            let ext = &b[b.len() - 4..];
            if contains_ci(ext, b".exe") { return SearchKind::ExeApp; }
            if contains_ci(ext, b".sys") { return SearchKind::SysDriver; }
            if contains_ci(ext, b".dll") { return SearchKind::DllLib; }
            if contains_ci(ext, b".wav") { return SearchKind::WavMedia; }
        }
        SearchKind::Other
    }
    pub fn push(&mut self, kind: SearchKind, disk_idx: u8, name: &str, path: &str, size_bytes: u64) {
        if self.count >= self.items.len() {
            return;
        }
        let mut it = SearchItem::empty();
        it.valid = true;
        it.kind = kind;
        it.disk_idx = disk_idx;
        it.size_bytes = size_bytes;
        let nb = name.as_bytes();
        let nl = nb.len().min(23);
        it.name[..nl].copy_from_slice(&nb[..nl]);
        it.name_len = nl;
        let pb = path.as_bytes();
        let pl = pb.len().min(47);
        it.path[..pl].copy_from_slice(&pb[..pl]);
        it.path_len = pl;
        self.items[self.count] = it;
        self.count += 1;
    }
    pub fn filter(&self, query: &str, cat: u8, out_idx: &mut [usize; 14]) -> usize {
        let qb = query.as_bytes();
        let mut n = 0usize;
        for i in 0..self.count {
            let it = &self.items[i];
            if !it.valid { continue; }
            let cat_ok = match cat {
                1 => it.kind == SearchKind::ExeApp,
                2 => it.kind == SearchKind::SysDriver,
                3 => it.kind == SearchKind::DllLib,
                4 => it.kind == SearchKind::WavMedia,
                _ => true,
            };
            if !cat_ok { continue; }
            if contains_ci(&it.name[..it.name_len], qb) || contains_ci(&it.path[..it.path_len], qb) {
                if n < out_idx.len() {
                    out_idx[n] = i;
                    n += 1;
                }
            }
        }
        n
    }
}
