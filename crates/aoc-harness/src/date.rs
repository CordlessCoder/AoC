use std::error::Error;
use std::fmt::Display;
use std::str::FromStr;

/// An Advent of Code event year, 2015 or later.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Year(u16);

impl Year {
    pub const FIRST: u16 = 2015;

    pub const fn new(year: u16) -> Option<Self> {
        if year < Self::FIRST {
            return None;
        }
        Some(Self(year))
    }

    pub fn get(self) -> u16 {
        self.0
    }
}

impl Display for Year {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for Year {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse()
            .ok()
            .and_then(Self::new)
            .ok_or(ParseError("expecting a year of 2015 or later"))
    }
}

/// A day of advent, 1 to 25. Whether a day exists in a given year is checked against the
/// configured event length (see [`crate::config::Config::event_days`]).
///
/// Displays as a two-digit number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Day(u8);

impl Day {
    pub const fn new(day: u8) -> Option<Self> {
        if day == 0 || day > 25 {
            return None;
        }
        Some(Self(day))
    }

    pub fn get(self) -> u8 {
        self.0
    }

    /// Module and benchmark-group name, e.g. `day02`.
    pub fn module(self) -> String {
        format!("day{self}")
    }
}

impl Display for Day {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:02}", self.0)
    }
}

impl FromStr for Day {
    type Err = ParseError;

    /// Accepts `2`, `02` and `day02`, so editor file names work as arguments.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let digits = s.strip_prefix("day").unwrap_or(s);
        digits
            .parse()
            .ok()
            .and_then(Self::new)
            .ok_or(ParseError("expecting a day number between 1 and 25"))
    }
}

impl<'de> serde::Deserialize<'de> for Day {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
}

/// A puzzle part, 1 or 2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Part(u8);

impl Part {
    pub const ONE: Self = Self(1);
    pub const TWO: Self = Self(2);

    pub const fn new(part: u8) -> Option<Self> {
        match part {
            1 | 2 => Some(Self(part)),
            _ => None,
        }
    }

    pub fn get(self) -> u8 {
        self.0
    }

    pub fn index(self) -> usize {
        usize::from(self.0 - 1)
    }
}

impl Display for Part {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for Part {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let digits = s.strip_prefix("part").unwrap_or(s);
        digits
            .parse()
            .ok()
            .and_then(Self::new)
            .ok_or(ParseError("expecting part 1 or 2"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseError(&'static str);

impl Error for ParseError {}

impl Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

/// The puzzle-release date in the Advent of Code server's time zone (UTC-5), if it falls inside
/// December. Returns the year and the day of month; the caller checks the event length.
pub fn release_date_today() -> Option<(Year, u8)> {
    use chrono::{Datelike, FixedOffset, Utc};
    let offset = FixedOffset::west_opt(5 * 3600)?;
    let today = Utc::now().with_timezone(&offset);
    if today.month() != 12 {
        return None;
    }
    let year = Year::new(u16::try_from(today.year()).ok()?)?;
    Some((year, u8::try_from(today.day()).ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_parses_editor_names() {
        assert_eq!("day07".parse::<Day>().unwrap().get(), 7);
        assert_eq!("7".parse::<Day>().unwrap().to_string(), "07");
        assert!("26".parse::<Day>().is_err());
        assert!("0".parse::<Day>().is_err());
    }

    #[test]
    fn year_rejects_pre_2015() {
        assert!("2014".parse::<Year>().is_err());
        assert_eq!("2015".parse::<Year>().unwrap().get(), 2015);
    }
}
