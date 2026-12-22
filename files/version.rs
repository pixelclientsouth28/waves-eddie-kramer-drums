//! Static build info for Waves Eddie Kramer Drums.

pub const BUILD_VERSION: &str  = "v3.6.8";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "7e069e58da22";
pub const BUILD_TIMESTAMP: u64 = 1752053258;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Waves Eddie Kramer Drums", BUILD_VERSION, BUILD_CHANNEL)
}
