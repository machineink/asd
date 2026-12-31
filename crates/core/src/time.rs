//! RFC 3339 text for Unix milliseconds. Small enough that a date library is not needed.

/// `1970-01-01T00:00:00Z` for 0. Whole seconds, UTC.
pub fn format(ms: i64) -> String {
    let secs = ms.div_euclid(1000);
    let (days, s) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Civil-from-days, Howard Hinnant's algorithm.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (
        doy - (153 * mp + 2) / 5 + 1,
        if mp < 10 { mp + 3 } else { mp - 9 },
    );
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        s / 3600,
        s / 60 % 60,
        s % 60
    )
}

/// Parse `YYYY-MM-DDTHH:MM:SS[.fff](Z|±HH:MM)`.
pub fn parse(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() < 20
        || !s.is_ascii()
        || b[4] != b'-'
        || b[7] != b'-'
        || b[13] != b':'
        || b[16] != b':'
    {
        return None;
    }
    if !matches!(b[10], b'T' | b't' | b' ') {
        return None;
    }
    let n = |r: std::ops::Range<usize>| -> Option<i64> {
        let t = s.get(r)?;
        t.bytes()
            .all(|c| c.is_ascii_digit())
            .then(|| t.parse().ok())?
    };
    let (y, m, d) = (n(0..4)?, n(5..7)?, n(8..10)?);
    let (hh, mm, ss) = (n(11..13)?, n(14..16)?, n(17..19)?);
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let last = match m {
        2 => 28 + i64::from(leap),
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return None,
    };
    if !(1..=last).contains(&d) || hh > 23 || mm > 59 || ss > 60 {
        return None;
    }
    let mut at = 19;
    let mut ms = 0;
    if b[at] == b'.' {
        let end = (at + 1..b.len()).find(|&i| !b[i].is_ascii_digit())?;
        if end == at + 1 {
            return None;
        }
        for i in 0..3 {
            ms = ms * 10
                + if at + 1 + i < end {
                    i64::from(b[at + 1 + i] - b'0')
                } else {
                    0
                };
        }
        at = end;
    }
    let offset = match &s[at..] {
        "Z" | "z" => 0,
        o if o.len() == 6 && o.as_bytes()[3] == b':' => {
            let v = n(at + 1..at + 3)? * 60 + n(at + 4..at + 6)?;
            match o.as_bytes()[0] {
                b'+' => v,
                b'-' => -v,
                _ => return None,
            }
        }
        _ => return None,
    };
    let y2 = y - i64::from(m <= 2);
    let era = y2.div_euclid(400);
    let yoe = y2.rem_euclid(400);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    Some((days * 86_400 + hh * 3600 + mm * 60 + ss - offset * 60) * 1000 + ms)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_instants() {
        assert_eq!(format(0), "1970-01-01T00:00:00Z");
        assert_eq!(parse("2026-12-30T16:11:18Z"), Some(1_798_647_078_000));
        assert_eq!(format(1_798_647_078_000), "2026-12-30T16:11:18Z");
        assert_eq!(
            parse("2024-02-29T00:00:00.25+01:00"),
            Some(1_709_161_200_250)
        );
        assert_eq!(format(-1), "1969-12-31T23:59:59Z");
    }
    #[test]
    fn every_day_round_trips() {
        for d in -200_000..200_000 {
            let ms = d * 86_400_000 + 3_723_000;
            if ms >= -62_167_219_200_000 {
                assert_eq!(parse(&format(ms)), Some(ms), "{}", format(ms));
            }
        }
    }
    #[test]
    fn nonsense_is_refused() {
        for s in [
            "",
            "2026-13-01T00:00:00Z",
            "2025-02-29T00:00:00Z",
            "2026-01-01T00:00:00",
            "2026-01-01T00:00:00.Z",
            "2026-01-01T00:00:00+0100",
            "２026-01-01T00:00:00Z",
        ] {
            assert_eq!(parse(s), None, "{s}");
        }
    }
}
