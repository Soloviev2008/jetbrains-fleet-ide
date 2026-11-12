//! Static build info for Jetbrains Fleet Ide.

pub const BUILD_VERSION: &str  = "v3.2.22";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "c65cacbb0f11";
pub const BUILD_TIMESTAMP: u64 = 1797769254;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Jetbrains Fleet Ide", BUILD_VERSION, BUILD_CHANNEL)
}
