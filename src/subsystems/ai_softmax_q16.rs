pub fn argmax_i32(scores: &[i32]) -> Option<usize> {
    scores.iter().enumerate().max_by_key(|&(_, &score)| score).map(|(i, _)| i)
}
