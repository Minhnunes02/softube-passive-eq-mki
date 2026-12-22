//! Static build info for Softube Passive Eq Mki.

pub const BUILD_VERSION: &str  = "v2.9.7";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "b5137fb450b8";
pub const BUILD_TIMESTAMP: u64 = 1708351683;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Softube Passive Eq Mki", BUILD_VERSION, BUILD_CHANNEL)
}
