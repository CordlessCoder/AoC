//! The per-year solution registry.
//!
//! Each year package lists its days once, in a `registry!` macro in its `lib.rs`:
//!
//! ```ignore
//! #[macro_export]
//! macro_rules! registry {
//!     ($then:path) => {
//!         $then! {
//!             krate: $crate,
//!             year: 2025,
//!             days: [
//!                 1 => day01 [part1(1) = part_one, part2(2) = part_two],
//!                 10 => day10 [part1(1) = part_one],
//!                 12 => day12 [],
//!             ],
//!         }
//!     };
//! }
//! registry!(aoc_harness::define_year);
//! ```
//!
//! Every listed day is solved by `solve` and `all`, which call its `part_one` and `part_two`.
//! Each bracketed part case also gets a test, `examples::dayNN_<case>`, that checks it on its
//! examples against `data/examples/<year>/answers.toml`; see [`crate::answers`]. The bracketed
//! cases are what gets benchmarked: `cargo time`, the Criterion `walltime` target and the
//! Gungraun `instructions` target all read them, so part 1 can be benchmarked while part 2 is
//! still a stub. A case is `name(kind) = function`, where the function path is relative to
//! the day module and `kind` is the part it answers (`1` or `2`), `parse` for parsing alone, or
//! `shared` for work both parts use. Case names become report identities such as
//! `2025/day02/part1`.
//!
//! A case may carry attributes, e.g. `#[cfg(feature = "nightly")]`. They apply to the case's
//! runtime registration. The Gungraun target leaves attributed cases out, because its list of
//! benchmarks is fixed when the macro expands.

use std::fmt::Display;
use std::hint::black_box;
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::date::{Day, Part, Year};

pub type SolveFn = fn(&str) -> Option<String>;
pub type BatchFn = fn(&str, u64) -> Duration;

/// What a benchmark case measures, from the original input string.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    /// Input string to answer, including parsing.
    Part,
    /// Parsing alone.
    Parse,
    /// Work both parts share.
    Shared,
}

impl Scope {
    pub fn describe(self) -> &'static str {
        match self {
            Self::Part => "input string to answer, including parsing",
            Self::Parse => "parsing only",
            Self::Shared => "work shared by both parts",
        }
    }
}

pub struct Case {
    pub name: &'static str,
    pub part: Option<u8>,
    pub scope: Scope,
    /// Solves once and formats the answer. Only part cases have one.
    pub answer: Option<SolveFn>,
    /// Runs the case `iterations` times on the same input and returns the elapsed time. The
    /// answer is formatted nowhere inside the loop.
    pub batch: BatchFn,
}

pub struct DayEntry {
    pub day: u8,
    pub module: &'static str,
    pub parts: [SolveFn; 2],
    pub cases: &'static [Case],
}

pub struct YearDef {
    pub year: u16,
    pub package: &'static str,
    pub manifest_dir: &'static str,
    /// Feature set the year package was built with, as recorded alongside measurements.
    pub features: &'static str,
    pub days: &'static [DayEntry],
}

impl YearDef {
    pub fn year(&self) -> Year {
        Year::new(self.year).expect("registry year is a literal of 2015 or later")
    }

    pub fn day(&self, day: Day) -> Option<&DayEntry> {
        self.days.iter().find(|entry| entry.day == day.get())
    }

    pub fn cases(&self) -> impl Iterator<Item = (&DayEntry, &Case)> {
        self.days
            .iter()
            .flat_map(|day| day.cases.iter().map(move |case| (day, case)))
    }

    pub fn case(&self, id: &str) -> Option<(&DayEntry, &Case)> {
        self.cases()
            .find(|(day, case)| self.case_id(day, case) == id)
    }

    /// Stable identity used in reports, e.g. `2025/day02/part1`.
    pub fn case_id(&self, day: &DayEntry, case: &Case) -> String {
        format!("{}/{}/{}", self.year, day.module, case.name)
    }
}

impl DayEntry {
    pub fn day(&self) -> Day {
        Day::new(self.day).expect("registry day is a literal between 1 and 25")
    }

    pub fn solve(&self, part: Part) -> SolveFn {
        self.parts[part.index()]
    }
}

impl Case {
    pub fn part(&self) -> Option<Part> {
        self.part.and_then(Part::new)
    }
}

pub fn answer<T: Display>(result: Option<T>) -> Option<String> {
    result.map(|answer| answer.to_string())
}

/// Runs `solve` on `input` `iterations` times. Input and result pass through `black_box`, so
/// every iteration solves anew.
pub fn time_batch<T>(solve: impl Fn(&str) -> T, input: &str, iterations: u64) -> Duration {
    let start = Instant::now();
    for _ in 0..iterations {
        black_box(solve(black_box(input)));
    }
    start.elapsed()
}

/// Expands a year's registry into `YEAR`, `DAYS`, `DEFINITION` and the `example` helpers used by
/// the day modules' tests. Invoke through the year's `registry!` macro.
#[macro_export]
macro_rules! define_year {
    (
        krate: $krate:tt,
        year: $year:literal,
        days: [
            $(
                $day:literal => $module:ident [
                    $( $(#[$attr:meta])* $case:ident ( $kind:tt ) = $($func:ident)::+ ),* $(,)?
                ]
            ),* $(,)?
        ] $(,)?
    ) => {
        pub const YEAR: u16 = $year;

        pub static DAYS: &[$crate::registry::DayEntry] = &[$(
            $crate::registry::DayEntry {
                day: $day,
                module: stringify!($module),
                parts: [
                    |input| $crate::registry::answer($krate::$module::part_one(input)),
                    |input| $crate::registry::answer($krate::$module::part_two(input)),
                ],
                cases: &[$(
                    $(#[$attr])*
                    $crate::__case!($case, $kind, $krate::$module::$($func)::+)
                ),*],
            }
        ),*];

        /// One test per registered part case, e.g. `examples::day01_part1`, checking it on its
        /// examples against `data/examples/<year>/answers.toml`.
        #[cfg(test)]
        mod examples {
            $($(
                $crate::__example_test!(
                    $year, $day, $module, $case, $kind, [$(#[$attr])*], $krate::$module::$($func)::+
                );
            )*)*
        }

        pub static DEFINITION: $crate::registry::YearDef = $crate::registry::YearDef {
            year: $year,
            package: env!("CARGO_PKG_NAME"),
            manifest_dir: env!("CARGO_MANIFEST_DIR"),
            features: if cfg!(feature = "unsafe_optimizations") {
                "unsafe_optimizations"
            } else {
                "default_features"
            },
            days: DAYS,
        };

        /// The day's example from `data/examples`, for tests. Panics with the path when missing.
        pub fn example(day: u8) -> String {
            $crate::registry::read_example($year, day, None)
        }

        /// The example for one part, `DD-P.txt`, falling back to `DD.txt`.
        pub fn example_part(day: u8, part: u8) -> String {
            $crate::registry::read_example($year, day, Some(part))
        }

        /// Runs a part on its examples and checks the answers recorded in
        /// `data/examples/<year>/answers.toml`; see `aoc_harness::answers`.
        #[track_caller]
        pub fn check_example<T: ::std::fmt::Display>(
            day: u8,
            part: u8,
            solve: impl Fn(&str) -> Option<T>,
        ) {
            $crate::answers::check_example($year, day, part, solve)
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __example_test {
    ($year:literal, $day:literal, $module:ident, $case:ident, 1, [$($attr:tt)*], $($func:tt)+) => {
        $crate::__example_test!(@emit $year, $day, $module, $case, 1, [$($attr)*], $($func)+);
    };
    ($year:literal, $day:literal, $module:ident, $case:ident, 2, [$($attr:tt)*], $($func:tt)+) => {
        $crate::__example_test!(@emit $year, $day, $module, $case, 2, [$($attr)*], $($func)+);
    };
    // Parse and shared cases answer no part.
    ($year:literal, $day:literal, $module:ident, $case:ident, $kind:ident, [$($attr:tt)*], $($func:tt)+) => {};
    (@emit $year:literal, $day:literal, $module:ident, $case:ident, $part:literal, [$($attr:tt)*], $($func:tt)+) => {
        $crate::__pastey::paste! {
            $($attr)*
            #[test]
            fn [<$module _ $case>]() {
                $crate::answers::check_example($year, $day, $part, $($func)+);
            }
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __case {
    ($name:ident, 1, $($func:tt)+) => { $crate::__case!(@part $name, 1, $($func)+) };
    ($name:ident, 2, $($func:tt)+) => { $crate::__case!(@part $name, 2, $($func)+) };
    ($name:ident, parse, $($func:tt)+) => { $crate::__case!(@other $name, Parse, $($func)+) };
    ($name:ident, shared, $($func:tt)+) => { $crate::__case!(@other $name, Shared, $($func)+) };
    (@part $name:ident, $part:literal, $($func:tt)+) => {
        $crate::registry::Case {
            name: stringify!($name),
            part: Some($part),
            scope: $crate::registry::Scope::Part,
            answer: Some(|input| $crate::registry::answer($($func)+(input))),
            batch: |input, iterations| $crate::registry::time_batch($($func)+, input, iterations),
        }
    };
    (@other $name:ident, $scope:ident, $($func:tt)+) => {
        $crate::registry::Case {
            name: stringify!($name),
            part: None,
            scope: $crate::registry::Scope::$scope,
            answer: None,
            batch: |input, iterations| $crate::registry::time_batch($($func)+, input, iterations),
        }
    };
}

#[doc(hidden)]
pub fn read_example(year: u16, day: u8, part: Option<u8>) -> String {
    let year = Year::new(year).expect("registry year");
    let day = Day::new(day).expect("example day between 1 and 25");
    let part = part.map(|part| Part::new(part).expect("example part 1 or 2"));
    crate::paths::read(year, day, part, crate::paths::InputKind::Example)
        .unwrap_or_else(|error| panic!("{error}"))
}
