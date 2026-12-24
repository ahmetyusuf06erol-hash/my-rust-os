#[derive(Copy, Clone)]
pub struct AppMeta {
    pub id: u8,
    pub name: &'static str,
    pub category: &'static str,
}

pub const APPS: [AppMeta; 6] = [
    AppMeta { id: 0, name: "Terminal", category: "Utilities" },
    AppMeta { id: 1, name: "Files", category: "System" },
    AppMeta { id: 2, name: "TaskMgr", category: "Utilities" },
    AppMeta { id: 3, name: "Settings", category: "System" },
    AppMeta { id: 4, name: "Notes", category: "Productivity" },
    AppMeta { id: 5, name: "Calc", category: "Utilities" },
];

pub fn find_app_by_prefix(q: &str) -> Option<AppMeta> {
    APPS.iter().find(|app| app.name.starts_with(q)).copied()
}
