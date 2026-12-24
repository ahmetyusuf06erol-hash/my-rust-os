#[derive(Copy, Clone, PartialEq, Eq)]
pub enum ShellCmd {
    Help,
    Clear,
    Ver,
    Ls,
    Run,
    Theme,
    Calc,
    Unknown,
}

pub fn parse_shell_cmd(line: &str) -> ShellCmd {
    let word = line.trim().split_ascii_whitespace().next().unwrap_or("");
    if word.eq_ignore_ascii_case("help") {
        ShellCmd::Help
    } else if word.eq_ignore_ascii_case("clear") {
        ShellCmd::Clear
    } else if word.eq_ignore_ascii_case("ver") {
        ShellCmd::Ver
    } else if word.eq_ignore_ascii_case("ls") {
        ShellCmd::Ls
    } else if word.eq_ignore_ascii_case("run") {
        ShellCmd::Run
    } else if word.eq_ignore_ascii_case("theme") {
        ShellCmd::Theme
    } else if word.eq_ignore_ascii_case("calc") {
        ShellCmd::Calc
    } else {
        ShellCmd::Unknown
    }
}
