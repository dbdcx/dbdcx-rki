//! Dates and times of ISO 8601.

/// The days since 1970 of a text that begins with `YYYY-MM-DD`.
pub fn date(text: &str) -> Option<i32> {
    let (date, rest) = text.trim().split_at_checked(10)?;
    if !(rest.is_empty() || rest.starts_with(['T', ' ', 'Z'])) {
        return None;
    }
    let mut parts = date.split('-').map(str::parse::<i32>);
    let (year, month, day) = (parts.next()?.ok()?, parts.next()?.ok()?, parts.next()?.ok()?);
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        2 => 28 + i32::from(leap),
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return None,
    };
    if !(1..=days).contains(&day) || parts.next().is_some() {
        return None;
    }
    // Years that begin in March, so that the leap day is the last one
    let (year, month) = if month > 2 {
        (year, month - 3)
    } else {
        (year - 1, month + 9)
    };
    let day_of_year = (153 * month + 2) / 5 + day - 1;
    Some(365 * year + year.div_euclid(4) - year.div_euclid(100) + year.div_euclid(400) + day_of_year - 719_468)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_are_days_since_1970() {
        for (text, days) in [
            ("1970-01-01", Some(0)),
            ("1969-12-31", Some(-1)),
            ("2000-02-29", Some(11_016)),
            ("2026-12-25T10:00:00", Some(20_812)),
            ("2026-12-25Z", Some(20_812)),
            ("2023-02-29", None),
            ("2023-13-01", None),
            ("2023-01-01x", None),
            ("25.12.2026", None),
        ] {
            assert_eq!(date(text), days, "{text}");
        }
    }
}
