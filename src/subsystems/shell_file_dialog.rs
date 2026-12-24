#[derive(Debug, PartialEq, Eq)]
enum FilterKind {
    All,
    Exe,
    Dll,
    Text,
    Image,
}

impl FilterKind {
    /// Checks if the file extension matches the filter kind.
    fn matches_ext(&self, ext: &str) -> bool {
        match self {
            FilterKind::All => true,
            FilterKind::Exe => ext == "exe",
            FilterKind::Dll => ext == "dll",
            FilterKind::Text => ext == "txt",
            FilterKind::Image => ["jpg", "jpeg", "png", "gif"].contains(&ext),
        }
    }

    /// Returns a list of file extensions that match the filter kind.
    fn extensions(&self) -> &'static [&'static str] {
        match self {
            FilterKind::All => &[],
            FilterKind::Exe => &["exe"],
            FilterKind::Dll => &["dll"],
            FilterKind::Text => &["txt"],
            FilterKind::Image => &["jpg", "jpeg", "png", "gif"],
        }
    }

    /// Returns a filter string for the given filter kind.
    fn filter_string(&self) -> &'static str {
        match self {
            FilterKind::All => "All Files (*.*)|*.*",
            FilterKind::Exe => "Executable Files (*.exe)|*.exe",
            FilterKind::Dll => "Dynamic Link Library Files (*.dll)|*.dll",
            FilterKind::Text => "Text Files (*.txt)|*.txt",
            FilterKind::Image => "Image Files (*.jpg;*.jpeg;*.png;*.gif)|*.jpg;*.jpeg;*.png;*.gif",
        }
    }

    /// Returns a filter description for the given filter kind.
    fn filter_description(&self) -> &'static str {
        match self {
            FilterKind::All => "All Files",
            FilterKind::Exe => "Executable Files",
            FilterKind::Dll => "Dynamic Link Library Files",
            FilterKind::Text => "Text Files",
            FilterKind::Image => "Image Files",
        }
    }
}
