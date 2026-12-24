fn count_changed_lines(a: &[u64], b: &[u64]) -> usize {
    a.iter().zip(b.iter()).filter(|&(x, y)| x != y).count()
}
