//! Static build info for Jetbrains Datalore Desktop.

pub const BUILD_VERSION: &str  = "v1.7.22";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "dc9d164a2f65";
pub const BUILD_TIMESTAMP: u64 = 1725201258;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Jetbrains Datalore Desktop", BUILD_VERSION, BUILD_CHANNEL)
}
