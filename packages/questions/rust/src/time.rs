//! Thin wrappers over `fgos_host_runtime::civil_time` for deadlines and default timestamps.

pub(crate) use fgos_host_runtime::civil_time::parse_rfc3339_millis;

/// Parses a strict RFC 3339 UTC instant (`YYYY-MM-DDTHH:MM:SS[.f...]Z`) into Unix milliseconds.
pub(crate) fn parse_utc_instant_millis(timestamp: &str) -> Option<i64> {
    if timestamp.as_bytes().get(10) != Some(&b'T') || !timestamp.ends_with('Z') {
        return None;
    }
    parse_rfc3339_millis(timestamp)
}

/// Formats Unix milliseconds as an RFC 3339 UTC instant (`YYYY-MM-DDTHH:MM:SS.mmmZ`).
pub(crate) fn format_utc_millis(unix_millis: i64) -> Option<String> {
    fgos_host_runtime::civil_time::format_unix_millis_rfc3339(unix_millis, 0)
}
