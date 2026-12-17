use std::fmt;

use crate::DomainError;

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

/// A day, which prints as `2026-12-17`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    year: u16,
    month: u8,
    day: u8,
}

impl Date {
    pub fn parse(text: &str) -> Result<Self, DomainError> {
        Self::read(text).ok_or_else(|| DomainError::Date(text.to_owned()))
    }

    fn read(text: &str) -> Option<Self> {
        let shaped = text.len() == 10
            && text.bytes().enumerate().all(|(i, b)| match i {
                4 | 7 => b == b'-',
                _ => b.is_ascii_digit(),
            });
        if !shaped {
            return None;
        }
        let date = Self {
            year: text[..4].parse().ok()?,
            month: text[5..7].parse().ok()?,
            day: text[8..].parse().ok()?,
        };
        let leap = date.year.is_multiple_of(4)
            && (!date.year.is_multiple_of(100) || date.year.is_multiple_of(400));
        let days = match date.month {
            2 if leap => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            1..=12 => 31,
            _ => return None,
        };
        (date.year >= 1970 && (1..=days).contains(&date.day)).then_some(date)
    }

    fn month_name(self) -> &'static str {
        MONTHS[usize::from(self.month) - 1]
    }

    /// For people: `December 17, 2026`.
    pub fn long(self) -> String {
        format!("{} {}, {}", self.month_name(), self.day, self.year)
    }

    /// For feeds, as RSS wants it: `Thu, 17 Dec 2026 00:00:00 GMT`.
    pub fn rfc_822(self) -> String {
        format!(
            "{}, {:02} {} {} 00:00:00 GMT",
            self.weekday(),
            self.day,
            &self.month_name()[..3],
            self.year
        )
    }

    /// Sakamoto's method.
    fn weekday(self) -> &'static str {
        const SHIFT: [u16; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let year = self.year - u16::from(self.month < 3);
        let shift = SHIFT[usize::from(self.month) - 1];
        let days = year + year / 4 - year / 100 + year / 400 + shift + u16::from(self.day);
        WEEKDAYS[usize::from(days % 7)]
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_real_days_are_dates() {
        for good in ["2026-12-17", "2028-02-29", "2000-02-29"] {
            assert_eq!(Date::parse(good).unwrap().to_string(), good);
        }
        for bad in [
            "",
            "2026-2-3",
            "2026-02-29",
            "2100-02-29",
            "2026-13-01",
            "2026-00-10",
            "2026-04-31",
            "2026-04-00",
            "17-12-2026",
            "2026-12-1é",
        ] {
            assert!(Date::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn dates_are_written_for_people_and_feeds() {
        let date = Date::parse("2026-12-17").unwrap();
        assert_eq!(date.long(), "December 17, 2026");
        assert_eq!(date.rfc_822(), "Thu, 17 Dec 2026 00:00:00 GMT");
        let leap = Date::parse("2028-02-29").unwrap();
        assert_eq!(leap.rfc_822(), "Tue, 29 Feb 2028 00:00:00 GMT");
        let january = Date::parse("2000-01-01").unwrap();
        assert_eq!(january.rfc_822(), "Sat, 01 Jan 2000 00:00:00 GMT");
    }
}
