//! Time in the contract's offset form (1.6): `2026-12-14T02:32:05.1234567+00:00`.
//! Up to 7 fractional digits, trailing zeros dropped, always UTC.

use time::OffsetDateTime;

pub fn now() -> String {
    offset_form(OffsetDateTime::now_utc())
}

pub fn offset_form(t: OffsetDateTime) -> String {
    let t = t.to_offset(time::UtcOffset::UTC);
    let ticks = t.nanosecond() / 100; // 100 ns units: 7 digits
    let mut fraction = format!("{ticks:07}");
    while fraction.ends_with('0') {
        fraction.pop();
    }
    let fraction = if fraction.is_empty() { String::new() } else { format!(".{fraction}") };
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}{}+00:00",
        t.year(),
        u8::from(t.month()),
        t.day(),
        t.hour(),
        t.minute(),
        t.second(),
        fraction
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::datetime;

    #[test]
    fn seven_digits_and_trailing_zeros_dropped() {
        assert_eq!(offset_form(datetime!(2026-12-14 02:32:05.123_456_7 UTC)), "2026-12-14T02:32:05.1234567+00:00");
        assert_eq!(offset_form(datetime!(2026-12-14 02:32:05.5 UTC)), "2026-12-14T02:32:05.5+00:00");
        assert_eq!(offset_form(datetime!(2026-12-14 01:10:00 UTC)), "2026-12-14T01:10:00+00:00");
    }

    #[test]
    fn another_offset_is_turned_to_utc() {
        assert_eq!(offset_form(datetime!(2026-12-14 10:32:05 +8)), "2026-12-14T02:32:05+00:00");
    }
}
