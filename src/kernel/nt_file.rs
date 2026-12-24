#[derive(Copy, Clone)]
pub struct OpenFile {
    pub in_use: bool,
    pub handle: u64,
    pub pos: usize,
    pub size: usize,
    pub path: [u8; 32],
    pub path_len: usize,
}

pub struct FileTable {
    pub files: [OpenFile; 16],
    pub next_handle: u64,
}

impl FileTable {
    pub const fn new() -> Self {
        FileTable {
            files: [OpenFile {
                in_use: false,
                handle: 0,
                pos: 0,
                size: 0,
                path: [0; 32],
                path_len: 0,
            }; 16],
            next_handle: 1,
        }
    }

    pub fn open(&mut self, path: &str, size: usize) -> Option<u64> {
        for file in self.files.iter_mut() {
            if !file.in_use {
                let handle = self.next_handle;
                self.next_handle += 1;
                file.in_use = true;
                file.handle = handle;
                file.pos = 0;
                file.size = size;
                file.path[..path.len()].copy_from_slice(path.as_bytes());
                file.path_len = path.len();
                return Some(handle);
            }
        }
        None
    }

    pub fn close(&mut self, handle: u64) -> bool {
        for file in self.files.iter_mut() {
            if file.in_use && file.handle == handle {
                file.in_use = false;
                return true;
            }
        }
        false
    }

    pub fn open_count(&self) -> usize {
        self.files.iter().filter(|f| f.in_use).count()
    }
}
