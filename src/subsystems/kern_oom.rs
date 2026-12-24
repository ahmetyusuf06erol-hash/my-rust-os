use core::cmp;

/// Calculates the Out Of Memory (OOM) score for a process.
///
/// # Arguments
///
/// * `mem_mb` - Memory usage of the process in megabytes.
/// * `total_mb` - Total available memory in megabytes.
/// * `is_system` - Whether the process is a system process.
///
/// # Returns
///
/// * `u16` - The OOM score of the process.
pub fn oom_score(mem_mb: u32, total_mb: u32, is_system: bool) -> u16 {
    let mem_percent = mem_mb * 100 / total_mb;
    let score = if is_system {
        mem_percent * 2
    } else {
        mem_percent
    };
    cmp::min(score, 1000) as u16
}

/// Picks the process with the highest OOM score to be terminated.
///
/// # Arguments
///
/// * `victims` - A slice of process names that are candidates for termination.
/// * `oom_scores` - A slice of OOM scores corresponding to the processes.
///
/// # Returns
///
/// * `Option<&str>` - The name of the process to be terminated, or `None` if no processes are available.
pub fn pick_victim<'a>(victims: &'a [&'a str], oom_scores: &'a [u16]) -> Option<&'a str> {
    let mut max_score = 0;
    let mut victim = None;
    for (i, &score) in oom_scores.iter().enumerate() {
        if score > max_score {
            max_score = score;
            victim = Some(victims[i]);
        }
    }
    victim
}

/// Finds the index of the process with the highest OOM score.
///
/// # Arguments
///
/// * `oom_scores` - A slice of OOM scores corresponding to the processes.
///
/// # Returns
///
/// * `Option<usize>` - The index of the process with the highest OOM score, or `None` if no processes are available.
pub fn find_highest_oom_score_index(oom_scores: &[u16]) -> Option<usize> {
    oom_scores.iter().enumerate().max_by_key(|&(_, &score)| score).map(|(i, _)| i)
}
