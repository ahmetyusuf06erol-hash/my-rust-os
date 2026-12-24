/// Represents the state of the notification drawer.
enum NotificationDrawerState {
    /// The drawer is open and notifications can be seen.
    Open,
    /// The drawer is in Do Not Disturb mode and notifications are hidden.
    DoNotDisturb,
    /// The drawer has unread notifications.
    Unread,
}

impl NotificationDrawerState {
    /// Toggles the Do Not Disturb mode.
    fn toggle_dnd(&mut self) {
        *self = match *self {
            NotificationDrawerState::DoNotDisturb => NotificationDrawerState::Open,
            _ => NotificationDrawerState::DoNotDisturb,
        };
    }
}
