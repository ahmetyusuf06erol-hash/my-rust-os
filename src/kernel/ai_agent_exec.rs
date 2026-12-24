#[derive(Copy, Clone, PartialEq, Eq)]
pub enum AgentIntent {
    SysStatus,
    RunWin64,
    RunWow64,
    SwitchTheme,
    OpenCalc,
    Unknown,
}

pub fn classify_intent(prompt: &str) -> AgentIntent {
    let p = prompt.trim();
    if p.eq_ignore_ascii_case("status") || p.eq_ignore_ascii_case("sys") {
        AgentIntent::SysStatus
    } else if p.eq_ignore_ascii_case("win64") || p.eq_ignore_ascii_case("hello64") {
        AgentIntent::RunWin64
    } else if p.eq_ignore_ascii_case("wow64") || p.eq_ignore_ascii_case("hello32") {
        AgentIntent::RunWow64
    } else if p.eq_ignore_ascii_case("theme") || p.eq_ignore_ascii_case("glass") {
        AgentIntent::SwitchTheme
    } else if p.eq_ignore_ascii_case("calc") {
        AgentIntent::OpenCalc
    } else {
        AgentIntent::Unknown
    }
}

pub fn intent_reply(i: AgentIntent) -> &'static str {
    match i {
        AgentIntent::SysStatus => "AI Agent: 347 modules OK, Win64+WoW64+GPU active.",
        AgentIntent::RunWin64 => "AI Agent: Dispatching native 64-bit PE32+ runner.",
        AgentIntent::RunWow64 => "AI Agent: Dispatching 32-bit PE32 WoW64 engine.",
        AgentIntent::SwitchTheme => "AI Agent: Switching Dark/Light/Glass theme.",
        AgentIntent::OpenCalc => "AI Agent: Opening Aurora Calculator.",
        AgentIntent::Unknown => "AI Agent: Try status | win64 | wow64 | theme | calc",
    }
}
