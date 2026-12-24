use core::str::FromStr;

/// Checks if the input string contains an environment variable token.
fn has_env_token(input: &str) -> bool {
    input.contains('%')
}

/// Finds the span of the first environment variable token in the input string.
fn find_first_token_span(input: &str) -> Option<(usize, usize)> {
    input.find('%').and_then(|start| {
        input[start + 1..].find('%').map(|end| (start, start + end + 2))
    })
}
