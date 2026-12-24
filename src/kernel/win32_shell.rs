#[derive(Copy, Clone, PartialEq, Eq)]
pub enum ShellVerb {
    Open,
    Edit,
    RunAs,
    Print,
    Unknown,
}

pub fn parse_verb(s: &str) -> ShellVerb {
    if s.eq_ignore_ascii_case("open") {
        ShellVerb::Open
    } else if s.eq_ignore_ascii_case("edit") {
        ShellVerb::Edit
    } else if s.eq_ignore_ascii_case("runas") {
        ShellVerb::RunAs
    } else if s.eq_ignore_ascii_case("print") {
        ShellVerb::Print
    } else {
        ShellVerb::Unknown
    }
}
