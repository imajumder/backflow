use serde::Serialize;

/// Information about the running application, shared with the frontend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppInfo {
    pub name: String,
    pub version: String,
}

impl AppInfo {
    pub fn current() -> Self {
        Self {
            name: "Desktop Canvas".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::AppInfo;

    #[test]
    fn current_app_info_is_populated() {
        let info = AppInfo::current();
        assert_eq!(info.name, "Desktop Canvas");
        assert!(!info.version.is_empty());
    }
}
