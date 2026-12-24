struct BTreeNode {
    keys: [u64; 8],
    count: usize,
}

impl BTreeNode {
    fn new() -> Self {
        BTreeNode {
            keys: [0; 8],
            count: 0,
        }
    }

    fn search_key(&self, key: u64) -> Option<usize> {
        self.keys[..self.count].binary_search(&key).ok()
    }

    fn insert_sorted(&mut self, key: u64) {
        if self.count < 8 {
            let pos = self.keys[..self.count].binary_search(&key).unwrap_or_else(|x| x);
            let mut new_keys = [0; 8];
            new_keys[..pos].copy_from_slice(&self.keys[..pos]);
            new_keys[pos] = key;
            new_keys[pos + 1..=pos + 1].copy_from_slice(&self.keys[pos..self.count]);
            self.keys = new_keys;
            self.count += 1;
        }
    }
}
