//! Workspace settings from `aoc.toml` at the repository root.

use std::collections::BTreeMap;
use std::fs;

use anyhow::{Context, Result, bail};
use serde::Deserialize;

use crate::date::{Day, Year};
use crate::paths;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Year used when a command is given no `--year` and `AOC_YEAR` is unset.
    pub default_year: u16,
    /// Event length by year: each entry applies from its year until the next entry.
    event_days: BTreeMap<u16, u8>,
}

impl Config {
    pub fn load() -> Result<Self> {
        let path = paths::root().join("aoc.toml");
        let text = fs::read_to_string(&path)
            .with_context(|| format!("reading workspace settings at {}", path.display()))?;
        Self::parse(&text).with_context(|| format!("parsing {}", path.display()))
    }

    pub fn parse(text: &str) -> Result<Self> {
        let config: Self = toml::from_str(text)?;
        Year::new(config.default_year).context("default_year must be 2015 or later")?;
        if config.event_days.is_empty() {
            bail!("event_days needs at least one entry");
        }
        Ok(config)
    }

    /// Number of puzzles in the event for `year`.
    pub fn event_days(&self, year: Year) -> u8 {
        self.event_days
            .range(..=year.get())
            .next_back()
            .or_else(|| self.event_days.iter().next())
            .map(|(_, &days)| days)
            .expect("event_days is checked non-empty on load")
    }

    /// Resolves the year for a command: explicit `--year`, then `AOC_YEAR`, then `default_year`.
    pub fn year(&self, explicit: Option<Year>) -> Result<Year> {
        if let Some(year) = explicit {
            return Ok(year);
        }
        if let Ok(env) = std::env::var("AOC_YEAR") {
            return env
                .parse()
                .with_context(|| format!("AOC_YEAR={env:?} is not a valid year"));
        }
        Ok(Year::new(self.default_year).expect("checked on load"))
    }

    /// Rejects days past the end of the event, e.g. day 13 of a 12-day year.
    pub fn check_day(&self, year: Year, day: Day) -> Result<()> {
        let days = self.event_days(year);
        if day.get() > days {
            bail!("{year} has {days} puzzles; day {day} does not exist");
        }
        Ok(())
    }

    /// All days of the event for `year`, in order.
    pub fn days(&self, year: Year) -> impl Iterator<Item = Day> {
        (1..=self.event_days(year)).filter_map(Day::new)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "default_year = 2025\n[event_days]\n2015 = 25\n2025 = 12\n";

    #[test]
    fn event_length_steps_by_year() {
        let config = Config::parse(SAMPLE).unwrap();
        let year = |y| Year::new(y).unwrap();
        assert_eq!(config.event_days(year(2015)), 25);
        assert_eq!(config.event_days(year(2024)), 25);
        assert_eq!(config.event_days(year(2025)), 12);
        assert_eq!(config.event_days(year(2031)), 12);
        assert_eq!(config.days(year(2024)).count(), 25);
        assert_eq!(config.days(year(2025)).count(), 12);
    }

    #[test]
    fn day_past_event_end_is_rejected() {
        let config = Config::parse(SAMPLE).unwrap();
        let day = |d| Day::new(d).unwrap();
        let y2025 = Year::new(2025).unwrap();
        assert!(config.check_day(y2025, day(12)).is_ok());
        assert!(config.check_day(y2025, day(13)).is_err());
        assert!(config.check_day(Year::new(2024).unwrap(), day(25)).is_ok());
    }
}
