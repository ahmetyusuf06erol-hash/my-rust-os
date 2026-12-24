pub fn matches_prefix_ci(candidate: &str, query: &str) -> bool {
    candidate.len() >= query.len() && candidate[..query.len()].eq_ignore_ascii_case(query)
}
