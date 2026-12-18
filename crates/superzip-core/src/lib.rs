//! Platform-independent core for superzip.
//!
//! Engines (extract, compact, compress, copy) land here in later issues so
//! they can be unit-tested without a webview. The Tauri crate only wraps
//! them as commands.

pub mod extract;

use serde::Serialize;

/// Operating system family the app was built for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Windows,
    Android,
    Other,
}

impl Platform {
    /// The platform of the current build target.
    pub const fn current() -> Self {
        if cfg!(target_os = "windows") {
            Platform::Windows
        } else if cfg!(target_os = "android") {
            Platform::Android
        } else {
            Platform::Other
        }
    }
}

/// What the running build can do. The UI hides features that are `false`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Capabilities {
    pub platform: Platform,
    /// In-place Windows (WOF) compaction. Windows only.
    pub compact: bool,
    pub extract: bool,
    pub compress: bool,
    pub copy: bool,
}

impl Capabilities {
    pub const fn for_platform(platform: Platform) -> Self {
        Capabilities {
            platform,
            compact: matches!(platform, Platform::Windows),
            extract: true,
            compress: true,
            copy: true,
        }
    }

    pub const fn current() -> Self {
        Self::for_platform(Platform::current())
    }
}

/// Basic app facts shown in the status bar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppInfo {
    pub name: &'static str,
    pub version: &'static str,
    pub capabilities: Capabilities,
}

pub fn app_info(version: &'static str) -> AppInfo {
    AppInfo {
        name: "superzip",
        version,
        capabilities: Capabilities::current(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_only_on_windows() {
        assert!(Capabilities::for_platform(Platform::Windows).compact);
        assert!(!Capabilities::for_platform(Platform::Android).compact);
        assert!(!Capabilities::for_platform(Platform::Other).compact);
    }

    #[test]
    fn core_features_everywhere() {
        for p in [Platform::Windows, Platform::Android, Platform::Other] {
            let c = Capabilities::for_platform(p);
            assert!(c.extract && c.compress && c.copy, "{p:?}");
        }
    }

    #[test]
    fn serialises_for_the_ui() {
        let json = serde_json::to_value(Capabilities::for_platform(Platform::Android)).unwrap();
        assert_eq!(json["platform"], "android");
        assert_eq!(json["compact"], false);
    }

    #[test]
    fn app_info_reports_name_and_version() {
        let info = app_info("1.2.3");
        assert_eq!(info.name, "superzip");
        assert_eq!(info.version, "1.2.3");
        assert_eq!(info.capabilities, Capabilities::current());
    }
}
