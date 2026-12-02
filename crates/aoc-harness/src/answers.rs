//! Recorded answers to the examples, in `data/examples/<year>/answers.toml`:
//!
//! ```toml
//! [day01]
//! part1 = "3"
//! part2 = 6
//!
//! [[day01.examples]]
//! input = "abc"
//! part1 = "4"
//! ```
//!
//! A value is a string or an integer and is compared with the part's formatted answer. `part1`
//! and `part2` under `[dayNN]` are checked against the example file that part runs on
//! (`<day>-<part>.txt` when that exists, else `<day>.txt`). A part with no entry is not checked.
//!
//! `[[dayNN.examples]]` adds examples written inline, for puzzles that give more than one. Each
//! is checked for the parts it records. An inline input that does not end in a newline gets one,
//! as every input file does. Benchmarks run only the example file.

use std::collections::BTreeMap;
use std::fmt::{self, Display};
use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Deserializer, de};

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
    days: BTreeMap<Day, DayAnswers>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct DayAnswers {
    part1: Option<Answer>,
    part2: Option<Answer>,
    #[serde(default)]
    examples: Vec<InlineExample>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct InlineExample {
    input: String,
    part1: Option<Answer>,
    part2: Option<Answer>,
}

/// A recorded answer, written as a string or an integer.
#[derive(Debug)]
struct Answer(String);

impl<'de> Deserialize<'de> for Answer {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor;

        impl de::Visitor<'_> for Visitor {
            type Value = Answer;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a string or an integer")
            }

            fn visit_str<E: de::Error>(self, text: &str) -> Result<Answer, E> {
                Ok(Answer(text.to_owned()))
            }

            fn visit_i64<E: de::Error>(self, number: i64) -> Result<Answer, E> {
                Ok(Answer(number.to_string()))
            }

            fn visit_u64<E: de::Error>(self, number: u64) -> Result<Answer, E> {
                Ok(Answer(number.to_string()))
            }
        }

        deserializer.deserialize_any(Visitor)
    }
}

fn for_part<'a>(
    part: Part,
    part1: &'a Option<Answer>,
    part2: &'a Option<Answer>,
) -> Option<&'a str> {
    let answer = if part == Part::ONE { part1 } else { part2 };
    answer.as_ref().map(|answer| answer.0.as_str())
}

/// An inline example that records an answer for the part being checked.
#[derive(Debug, Clone, Copy)]
pub struct Inline<'a> {
    /// Position among the day's `[[dayNN.examples]]`, from 1.
    pub number: usize,
    pub input: &'a str,
    pub answer: &'a str,
}

impl Inline<'_> {
    /// The input itself when it is one short line, else `inline example <number>`.
    pub fn label(&self) -> String {
        let input = self.input.trim_end();
        if !input.contains('\n') && input.chars().count() <= 40 {
            format!("{input:?}")
        } else {
            format!("inline example {}", self.number)
        }
    }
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
        let mut days: BTreeMap<Day, DayAnswers> = toml::from_str(text)?;
        for (day, answers) in &mut days {
            for (index, example) in answers.examples.iter_mut().enumerate() {
                if example.part1.is_none() && example.part2.is_none() {
                    bail!(
                        "inline example {} of day{day} records no answer; give it part1 or part2",
                        index + 1
                    );
                }
                if !example.input.ends_with('\n') {
                    example.input.push('\n');
                }
            }
        }
        Ok(Self { days })
    }

    /// The answer recorded for the part's example file.
    pub fn get(&self, day: Day, part: Part) -> Option<&str> {
        let answers = self.days.get(&day)?;
        for_part(part, &answers.part1, &answers.part2)
    }

    /// The inline examples that record an answer for this part.
    pub fn inline(&self, day: Day, part: Part) -> impl Iterator<Item = Inline<'_>> {
        let examples = self
            .days
            .get(&day)
            .map_or(&[][..], |answers| &answers.examples);
        examples
            .iter()
            .enumerate()
            .filter_map(move |(index, example)| {
                Some(Inline {
                    number: index + 1,
                    input: &example.input,
                    answer: for_part(part, &example.part1, &example.part2)?,
                })
            })
    }

    /// Runs `solve` on every example of the part that records an answer: the example file, read
    /// through `file` as `(label, input)` only when it has one, and the inline examples. Errs
    /// with a line for each wrong answer. A panic counts as one, so the others are still run.
    fn check<T: Display>(
        &self,
        day: Day,
        part: Part,
        file: impl FnOnce() -> (String, String),
        solve: impl Fn(&str) -> Option<T>,
    ) -> Result<(), String> {
        let mut checked = 0;
        let mut wrong = Vec::new();
        let mut check = |label: &str, input: &str, want: &str| {
            checked += 1;
            let answer = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                solve(input).map(|answer| answer.to_string())
            }));
            match answer {
                Ok(Some(got)) if got == want => {}
                Ok(Some(got)) => {
                    wrong.push(format!("{label}: answered {got:?}, expected {want:?}"));
                }
                Ok(None) => wrong.push(format!("{label}: returned no answer, expected {want:?}")),
                Err(_) => wrong.push(format!("{label}: panicked, expected {want:?}")),
            }
        };
        if let Some(want) = self.get(day, part) {
            let (label, input) = file();
            check(&label, &input, want);
        }
        for example in self.inline(day, part) {
            check(&example.label(), example.input, example.answer);
        }
        if wrong.is_empty() {
            return Ok(());
        }
        Err(format!(
            "wrong on {} of {checked} examples:\n  {}",
            wrong.len(),
            wrong.join("\n  ")
        ))
    }
}

/// Runs `solve` on every example of one part that records an answer, and checks each. A part
/// with no recorded answer is not run. The tests that `define_year!` generates for each
/// registered case call this, and custom tests can call it through the year's `check_example`.
#[track_caller]
pub fn check_example<T: Display>(year: u16, day: u8, part: u8, solve: impl Fn(&str) -> Option<T>) {
    let year = Year::new(year).expect("registry year");
    let day = Day::new(day).expect("example day between 1 and 25");
    let part = Part::new(part).expect("example part 1 or 2");
    let answers = ExampleAnswers::load(year).unwrap_or_else(|error| panic!("{error:#}"));
    let file = || {
        let input = paths::read(year, day, Some(part), InputKind::Example)
            .unwrap_or_else(|error| panic!("{error}"));
        let label = paths::show(&paths::example_path(year, day, Some(part)));
        (label, input)
    };
    if let Err(wrong) = answers.check(day, part, file, solve) {
        panic!(
            "{year} day {day} part {part} is {wrong}\n(answers from {})",
            paths::show(&path(year))
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(day: u8) -> Day {
        Day::new(day).unwrap()
    }

    #[test]
    fn parses_strings_and_integers() {
        let answers = ExampleAnswers::parse(
            "[day01]\npart1 = \"3\"\npart2 = 6\n[day11]\npart1 = \"a\\nb\"\n",
        )
        .unwrap();
        assert_eq!(answers.get(day(1), Part::ONE), Some("3"));
        assert_eq!(answers.get(day(1), Part::TWO), Some("6"));
        assert_eq!(answers.get(day(11), Part::ONE), Some("a\nb"));
        assert_eq!(answers.get(day(11), Part::TWO), None);
        assert_eq!(answers.get(day(2), Part::ONE), None);
    }

    #[test]
    fn rejects_malformed_entries() {
        for text in [
            "[day01]\npart3 = \"1\"\n",
            "[day26]\npart1 = \"1\"\n",
            "[day01]\npart1 = 1.5\n",
            "day01 = \"1\"\n",
            "[[day01.examples]]\ninput = \"x\"\n",
            "[[day01.examples]]\npart1 = \"1\"\n",
            "[[day01.examples]]\ninput = \"x\"\nanswer = \"1\"\n",
        ] {
            assert!(ExampleAnswers::parse(text).is_err(), "accepted {text:?}");
        }
    }

    const INLINE: &str = r#"
[day02]
part1 = "file"

[[day02.examples]]
input = "abc"
part1 = 3

[[day02.examples]]
input = "only part two"
part2 = "13"

[[day02.examples]]
input = '''
first line
second line
'''
part1 = "two"
part2 = "lines"

[[day03.examples]]
input = "no table for day 3"
part1 = "x"
"#;

    #[test]
    fn inline_examples_by_part() {
        let answers = ExampleAnswers::parse(INLINE).unwrap();
        let ones: Vec<_> = answers.inline(day(2), Part::ONE).collect();
        assert_eq!(ones.len(), 2);
        assert_eq!(
            (ones[0].number, ones[0].input, ones[0].answer),
            (1, "abc\n", "3")
        );
        assert_eq!(ones[0].label(), "\"abc\"");
        assert_eq!(
            (ones[1].number, ones[1].input, ones[1].answer),
            (3, "first line\nsecond line\n", "two")
        );
        assert_eq!(ones[1].label(), "inline example 3");
        let twos: Vec<_> = answers
            .inline(day(2), Part::TWO)
            .map(|e| e.number)
            .collect();
        assert_eq!(twos, [2, 3]);
        assert_eq!(answers.inline(day(3), Part::ONE).count(), 1);
        assert_eq!(answers.get(day(3), Part::ONE), None);
        assert_eq!(answers.inline(day(4), Part::ONE).count(), 0);
    }

    #[test]
    fn check_reports_every_wrong_example() {
        let answers = ExampleAnswers::parse(INLINE).unwrap();
        let file = || ("02.txt".to_owned(), "file contents\n".to_owned());
        let lines = |input: &str| Some(input.lines().count());
        let wrong = answers.check(day(2), Part::ONE, file, lines).unwrap_err();
        assert_eq!(
            wrong,
            "wrong on 3 of 3 examples:\n  02.txt: answered \"1\", expected \"file\"\n  \
             \"abc\": answered \"1\", expected \"3\"\n  \
             inline example 3: answered \"2\", expected \"two\""
        );

        let unsolved = |_: &str| None::<u8>;
        let wrong = answers
            .check(day(2), Part::TWO, file, unsolved)
            .unwrap_err();
        assert!(wrong.starts_with("wrong on 2 of 2 examples:\n  \"only part two\": returned no"));

        let right = |input: &str| Some(if input == "abc\n" { "3" } else { "file" });
        let partial = answers.check(day(2), Part::ONE, file, right).unwrap_err();
        assert!(partial.starts_with("wrong on 1 of 3 examples:\n  inline example 3:"));

        let panics = |input: &str| {
            assert_eq!(input, "abc\n", "panics on every other example");
            Some("3")
        };
        let wrong = answers.check(day(2), Part::ONE, file, panics).unwrap_err();
        assert!(wrong.starts_with("wrong on 2 of 3 examples:\n  02.txt: panicked,"));

        let never = || -> (String, String) { panic!("day 3 has no answer for its file") };
        let fine = |_: &str| Some("x");
        assert_eq!(answers.check(day(3), Part::ONE, never, fine), Ok(()));
    }
}
