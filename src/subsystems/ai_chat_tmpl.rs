/// Represents the role of a message in a chat system.
#[derive(Debug, PartialEq, Eq)]
pub enum Role {
    System,
    User,
    Assistant,
    Tool,
}

impl Role {
    /// Returns a string prefix for the role.
    pub fn role_prefix(&self) -> &'static str {
        match self {
            Role::System => "system",
            Role::User => "user",
            Role::Assistant => "assistant",
            Role::Tool => "tool",
        }
    }

    /// Checks if the role is a user.
    pub fn is_user(&self) -> bool {
        matches!(self, Role::User)
    }

    /// Checks if the role is an assistant.
    pub fn is_assistant(&self) -> bool {
        matches!(self, Role::Assistant)
    }
}
