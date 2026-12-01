//! Recorded answers to the examples, in `data/examples/<year>/answers.toml`:
//!
//! ```toml
//! [day01]
//! part1 = "3"
//! part2 = 6
//! ```
//!
//! A value is a string or an integer and is compared with the part's formatted answer. Each part
//! is checked against the example it runs on (`<day>-<part>.txt` when that exists, else
//! `<day>.txt`). A part with no entry has no recorded answer.

use std::collections::BTreeMap;
use std::fmt::Display;
use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result, bail};

use crate::date::{Day, Part, Year};
use crate::paths::{self, InputKind};

pub fn path(year: Year) -> PathBuf {
    paths::data_dir()
        .join("examples")
        .join(year.to_string())
        .join("answers.toml")
}

#[derive(Debug, Default)]
pub struct ExampleAnswers {
    answers: BTreeMap<(Day, Part), String>,
}

impl ExampleAnswers {
    /// The year's recorded answers; none when the file does not exist.
    pub fn load(year: Year) -> Result<Self> {
        let path = path(year);
        match fs::read_to_string(&path) {
            Ok(text) => Self::parse(&text).with_context(|| format!("in {}", paths::show(&path))),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error).with_context(|| format!("reading {}", paths::show(&path))),
        }
    }

    pub fn parse(text: &str) -> Result<Self> {
        let table: toml::Table = toml::from_str(text)?;
        let mut answers = BTreeMap::new();
        for (day_key, parts) in table {
            let day: Day = day_key
                .parse()
                .with_context(|| format!("[{day_key}] is not a day"))?;
            let Some(parts) = parts.as_table() else {
                bail!("[{day_key}] must be a table of part1 and part2");
            };
            for (part_key, value) in parts {
                let part: Part = part_key
                    .parse()
                    .with_context(|| format!("{day_key}.{part_key} is not part1 or part2"))?;
                let answer = match value {
                    toml::Value::String(text) => text.clone(),
                    toml::Value::Integer(number) => number.to_string(),
                    _ => bail!("{day_key}.{part_key} must be a string or an integer"),
                };
                answers.insert((day, part), answer);
            }
        }
        Ok(Self { answers })
    }

    pub fn get(&self, day: Day, part: Part) -> Option<&str> {
        self.answers.get(&(day, part)).map(String::as_str)
    }
}

/// Runs `solve` on the example for one part and checks it against the recorded answer. With no
/// recorded answer the part must return `None`, so a stub passes and a new answer gets recorded
/// rather than ignored. Used by the day modules' tests through the year's `check_example`.
#[track_caller]
pub fn check_example<T: Display>(year: u16, day: u8, part: u8, solve: impl Fn(&str) -> Option<T>) {
    let year = Year::new(year).expect("registry year");
    let day = Day::new(day).expect("example day between 1 and 25");
    let part = Part::new(part).expect("example part 1 or 2");
    let input = paths::read(year, day, Some(part), InputKind::Example)
        .unwrap_or_else(|error| panic!("{error}"));
    let answers = ExampleAnswers::load(year).unwrap_or_else(|error| panic!("{error:#}"));
    let got = solve(&input).map(|answer| answer.to_string());
    let file = paths::show(&path(year));
    match (answers.get(day, part), got) {
        (Some(want), Some(got)) => assert!(
            got == want,
            "{year} day {day} part {part} answered {got:?} on its example; {file} records {want:?}"
        ),
        (Some(_), None) => panic!(
            "{year} day {day} part {part} returned no answer, but {file} records one for its example"
        ),
        (None, Some(got)) => panic!(
            "{year} day {day} part {part} answered {got:?} on its example, which {file} does not \
             record. Add `part{part} = \"...\"` under [day{day}] once you have checked it."
        ),
        (None, None) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_strings_and_integers() {
        let answers = ExampleAnswers::parse(
            "[day01]\npart1 = \"3\"\npart2 = 6\n[day11]\npart1 = \"a\\nb\"\n",
        )
        .unwrap();
        let day = |d| Day::new(d).unwrap();
        assert_eq!(answers.get(day(1), Part::ONE), Some("3"));
        assert_eq!(answers.get(day(1), Part::TWO), Some("6"));
        assert_eq!(answers.get(day(11), Part::ONE), Some("a\nb"));
        assert_eq!(answers.get(day(11), Part::TWO), None);
        assert_eq!(answers.get(day(2), Part::ONE), None);
    }

    #[test]
    fn rejects_malformed_entries() {
        assert!(ExampleAnswers::parse("[day01]\npart3 = \"1\"\n").is_err());
        assert!(ExampleAnswers::parse("[day26]\npart1 = \"1\"\n").is_err());
        assert!(ExampleAnswers::parse("[day01]\npart1 = 1.5\n").is_err());
        assert!(ExampleAnswers::parse("day01 = \"1\"\n").is_err());
    }
}
