/// Represents an application with a name, category, and rating.
pub struct App {
    /// Name of the application.
    pub name: &'static str,
    /// Category of the application.
    pub category: &'static str,
    /// Rating of the application (0-100).
    pub rating: u8,
}

/// Represents a collection of applications.
pub struct AppStore {
    /// Slice of applications.
    apps: &'static [App],
}

impl AppStore {
    /// Creates a new `AppStore` with the given applications.
    pub fn new(apps: &'static [App]) -> Self {
        AppStore { apps }
    }

    /// Calculates the average rating of all applications in the store, scaled by 10.
    pub fn avg_rating_x10(&self) -> u32 {
        let sum: u32 = self.apps.iter().map(|app| app.rating as u32).sum();
        let count = self.apps.len() as u32;
        sum * 10 / count
    }

    /// Finds the name of the first application in the store that belongs to the given category.
    pub fn category_name(&self, category: &str) -> Option<&'static str> {
        self.apps.iter().find(|app| app.category == category).map(|app| app.name)
    }
}
