//! Pure Gregorian civil-date conversion and RFC 3339 helpers for deadlines and default timestamps.
//! Kept self-contained so this domain crate takes no infrastructure dependency.

const DAYS_PER_ERA: i64 = 146_097;
const EPOCH_ADJUSTMENT_DAYS: i64 = 719_468;

fn is_leap_year(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn days_from_civil(year: i64, month: u32, day: u32) -> Option<i64> {
    let month_days = [
        31,
        if is_leap_year(year) { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    if !(1..=12).contains(&month) || !(1..=month_days[(month - 1) as usize]).contains(&day) {
        return None;
    }
    let adjusted_year = year - i64::from(month <= 2);
    let adjusted_month = if month <= 2 {
        i64::from(month) + 9
    } else {
        i64::from(month) - 3
    };
    let era = if adjusted_year >= 0 {
        adjusted_year
    } else {
        adjusted_year - 399
    } / 400;
    let year_of_era = adjusted_year - era * 400;
    let day_of_year = (153 * adjusted_month + 2) / 5 + i64::from(day) - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    Some(era * DAYS_PER_ERA + day_of_era - EPOCH_ADJUSTMENT_DAYS)
}

fn civil_from_days(days_since_epoch: i64) -> (i64, u32, u32) {
    let z = days_since_epoch + EPOCH_ADJUSTMENT_DAYS;
    let era = if z >= 0 { z } else { z - (DAYS_PER_ERA - 1) } / DAYS_PER_ERA;
    let day_of_era = z - era * DAYS_PER_ERA;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = if month_prime < 10 {
        month_prime + 3
    } else {
        month_prime - 9
    };
    year += i64::from(month <= 2);
    (year, month as u32, day as u32)
}

fn digits(value: &str) -> Option<i64> {
    (!value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| value.parse().ok())
        .flatten()
}

/// Parses an RFC 3339 instant (`Z` or `±HH:MM` offset) into Unix milliseconds.
pub(crate) fn parse_rfc3339_millis(timestamp: &str) -> Option<i64> {
    let bytes = timestamp.as_bytes();
    if bytes.len() < 20
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !matches!(bytes[10], b'T' | b't')
        || bytes[13] != b':'
        || bytes[16] != b':'
    {
        return None;
    }
    let year = digits(timestamp.get(0..4)?)?;
    let month = u32::try_from(digits(timestamp.get(5..7)?)?).ok()?;
    let day = u32::try_from(digits(timestamp.get(8..10)?)?).ok()?;
    let midnight = days_from_civil(year, month, day)?.checked_mul(86_400_000)?;
    let hour = digits(timestamp.get(11..13)?)?;
    let minute = digits(timestamp.get(14..16)?)?;
    let second = digits(timestamp.get(17..19)?)?;
    if hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    let mut position = 19;
    let mut fraction = 0_i64;
    if bytes.get(position) == Some(&b'.') {
        position += 1;
        let start = position;
        while bytes.get(position).is_some_and(u8::is_ascii_digit) {
            if position - start < 3 {
                fraction += i64::from(bytes[position] - b'0') * [100, 10, 1][position - start];
            }
            position += 1;
        }
        if start == position {
            return None;
        }
    }
    let offset_seconds = match bytes.get(position)? {
        b'Z' | b'z' if position + 1 == bytes.len() => 0_i64,
        sign @ (b'+' | b'-') if position + 6 == bytes.len() && bytes[position + 3] == b':' => {
            let hours = digits(timestamp.get(position + 1..position + 3)?)?;
            let minutes = digits(timestamp.get(position + 4..position + 6)?)?;
            if hours > 23 || minutes > 59 {
                return None;
            }
            (hours * 3_600 + minutes * 60) * if *sign == b'+' { 1 } else { -1 }
        }
        _ => return None,
    };
    let time_ms = (hour * 3_600 + minute * 60 + second - offset_seconds).checked_mul(1_000)?;
    midnight.checked_add(time_ms)?.checked_add(fraction)
}

/// Parses a strict RFC 3339 UTC instant (`YYYY-MM-DDTHH:MM:SS[.f...]Z`) into Unix milliseconds.
pub(crate) fn parse_utc_instant_millis(timestamp: &str) -> Option<i64> {
    if timestamp.as_bytes().get(10) != Some(&b'T') || !timestamp.ends_with('Z') {
        return None;
    }
    parse_rfc3339_millis(timestamp)
}

/// Formats Unix milliseconds as an RFC 3339 UTC instant (`YYYY-MM-DDTHH:MM:SS.mmmZ`).
pub(crate) fn format_utc_millis(unix_millis: i64) -> Option<String> {
    let total_seconds = unix_millis.div_euclid(1_000);
    let millis = unix_millis.rem_euclid(1_000);
    let days = total_seconds.div_euclid(86_400);
    let seconds_of_day = total_seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let hour = seconds_of_day / 3_600;
    let minute = seconds_of_day % 3_600 / 60;
    let second = seconds_of_day % 60;
    Some(format!(
        "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{millis:03}Z"
    ))
}
