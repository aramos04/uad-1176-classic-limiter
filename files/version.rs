//! Static build info for Uad 1176 Classic Limiter.

pub const BUILD_VERSION: &str  = "v3.0.6";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "dafad8a2a450";
pub const BUILD_TIMESTAMP: u64 = 1758449895;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Uad 1176 Classic Limiter", BUILD_VERSION, BUILD_CHANNEL)
}
