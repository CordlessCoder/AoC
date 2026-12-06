//! Gungraun instruction-count benchmarks generated from a year's registry.
//!
//! A year's `benches/instructions.rs` is one line, `aoc_2025::registry!(aoc_harness::instructions_main);`.
//! Each registered day becomes a benchmark group named after its module (`day02`) holding one
//! benchmark per case (`part1`), so reports and filters read `instructions::day02::part1`.
//! Results land under `target/gungraun/<package>/instructions/`, which keeps years apart.
//!
//! Each feature set has `_cold` and `_warm` runs.
//! Gungraun keeps their baselines separate.

use crate::date::{Day, Part, Year};
use crate::paths::{self, InputKind};

/// Environment the benchmarks need from the caller. Gungraun clears the rest.
pub const PASS_THROUGH_ENVS: [&str; 3] = ["AOC_ROOT", "AOC_DATA_DIR", "AOC_INPUT"];

/// Gungraun `setup`: reads the input outside the measured function. `part` is 0 for cases that
/// answer no part. Panics with the fix when the input is missing; Gungraun shows the message.
pub fn load_input(year: u16, day: u8, part: u8) -> String {
    let year = Year::new(year).expect("registry year");
    let day = Day::new(day).expect("registry day");
    let kind = InputKind::from_env().unwrap_or_else(|error| panic!("{error}"));
    paths::read(year, day, Part::new(part), kind).unwrap_or_else(|error| panic!("{error}"))
}

#[doc(hidden)]
pub fn warm_input(year: u16, day: u8, part: u8, solve: fn(&str)) -> String {
    let input = load_input(year, day, part);
    solve(&input);
    input
}

#[macro_export]
macro_rules! instructions_main {
    (krate: $krate:tt, year: $year:literal, days: [ $($days:tt)* ] $(,)?) => {
        $crate::__instructions!(@munch $krate, $year, [] $($days)*);
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __instructions {
    (@munch $krate:tt, $year:literal, [$($groups:ident)*]
        $day:literal => $module:ident [ $($cases:tt)* ] $(, $($rest:tt)*)?
    ) => {
        $crate::__instructions!(
            @cases $krate, $year, [$($groups)*], $day, $module, [], [$($cases)*], [$($($rest)*)?]
        );
    };
    // Cases with attributes are left out; see the registry docs.
    (@cases $krate:tt, $year:literal, [$($groups:ident)*], $day:literal, $module:ident,
        [$($kept:tt)*],
        [ $(#[$attr:meta])+ $case:ident ( $kind:tt ) = $($func:ident)::+ $(, $($tail:tt)*)? ],
        [$($rest:tt)*]
    ) => {
        $crate::__instructions!(
            @cases $krate, $year, [$($groups)*], $day, $module, [$($kept)*], [$($($tail)*)?],
            [$($rest)*]
        );
    };
    (@cases $krate:tt, $year:literal, [$($groups:ident)*], $day:literal, $module:ident,
        [$($kept:tt)*],
        [ $case:ident ( $kind:tt ) = $($func:ident)::+ $(, $($tail:tt)*)? ],
        [$($rest:tt)*]
    ) => {
        $crate::__instructions!(
            @cases $krate, $year, [$($groups)*], $day, $module,
            [$($kept)* { $case, $kind, $($func)::+ }], [$($($tail)*)?], [$($rest)*]
        );
    };
    // A day with nothing left to benchmark.
    (@cases $krate:tt, $year:literal, [$($groups:ident)*], $day:literal, $module:ident,
        [], [], [$($rest:tt)*]
    ) => {
        $crate::__instructions!(@munch $krate, $year, [$($groups)*] $($rest)*);
    };
    (@cases $krate:tt, $year:literal, [$($groups:ident)*], $day:literal, $module:ident,
        [$({ $case:ident, $kind:tt, $($func:tt)+ })+], [], [$($rest:tt)*]
    ) => {
        $crate::__pastey::paste! {
            mod [<__ $module>] {
                use $crate::bench::{load_input, warm_input};
                $(
                    $crate::__instructions_case!(
                        $krate, $module, $year, $day, $case, $kind, $($func)+
                    );
                )+

                // The `;` form: the `,` form re-invokes the macro unqualified.
                ::gungraun::library_benchmark_group!(name = $module; benchmarks = $($case),+);
            }
            use [<__ $module>]::$module;
        }
        $crate::__instructions!(@munch $krate, $year, [$($groups)* $module] $($rest)*);
    };
    (@munch $krate:tt, $year:literal, []) => {
        fn main() {
            eprintln!(
                "No cases are registered for benchmarking in {}. \
                 Add them to the registry in src/lib.rs.",
                $year
            );
        }
    };
    (@munch $krate:tt, $year:literal, [$($groups:ident)+]) => {
        ::gungraun::main!(
            config = ::gungraun::LibraryBenchmarkConfig::default()
                .pass_through_envs($crate::bench::PASS_THROUGH_ENVS);
            library_benchmark_groups = $($groups),+
        );
    };
}

/// One benchmark function. The part is spelled out as a literal so Gungraun's label reads
/// `load_input(2025, 2, 1)`; parse and shared cases load the day's default input (part 0).
#[doc(hidden)]
#[macro_export]
macro_rules! __instructions_case {
    ($krate:tt, $module:ident, $year:literal, $day:literal, $case:ident, 1, $($func:tt)+) => {
        $crate::__instructions_case!(@emit $krate, $module, $year, $day, 1, $case, $($func)+);
    };
    ($krate:tt, $module:ident, $year:literal, $day:literal, $case:ident, 2, $($func:tt)+) => {
        $crate::__instructions_case!(@emit $krate, $module, $year, $day, 2, $case, $($func)+);
    };
    ($krate:tt, $module:ident, $year:literal, $day:literal, $case:ident, $kind:ident, $($func:tt)+) => {
        $crate::__instructions_case!(@emit $krate, $module, $year, $day, 0, $case, $($func)+);
    };
    (@emit $krate:tt, $module:ident, $year:literal, $day:literal, $part:literal, $case:ident, $($func:tt)+) => {
        $crate::__pastey::paste! {
            #[unsafe(export_name = concat!("aoc_solve_", stringify!($year), "_", stringify!($module), "_", stringify!($case)))]
            #[inline(never)]
            fn [< $case _solve >](input: &str) {
                ::std::hint::black_box($krate::$module::$($func)+(::std::hint::black_box(input)));
            }

            // Reset the counters on entry to the final solve, preserving the simulated cache.
            #[::gungraun::library_benchmark(config = {
                let entry = concat!("aoc_solve_", stringify!($year), "_", stringify!($module), "_", stringify!($case));
                let mut config = ::gungraun::LibraryBenchmarkConfig::default();
                config.tool(
                    ::gungraun::Callgrind::with_args([format!("--zero-before={entry}")])
                        .entry_point(::gungraun::EntryPoint::Custom(entry.into()))
                );
                config
            })]
            #[cfg_attr(feature = "unsafe_optimizations", bench::unsafe_optimizations_cold(
                args = ($year, $day, $part), setup = load_input))]
            #[cfg_attr(feature = "unsafe_optimizations", bench::unsafe_optimizations_warm(
                args = ($year, $day, $part, [< $case _solve >]), setup = warm_input))]
            #[cfg_attr(not(feature = "unsafe_optimizations"), bench::default_features_cold(
                args = ($year, $day, $part), setup = load_input))]
            #[cfg_attr(not(feature = "unsafe_optimizations"), bench::default_features_warm(
                args = ($year, $day, $part, [< $case _solve >]), setup = warm_input))]
            pub fn $case(input: String) -> String {
                [< $case _solve >](input.as_str());
                input
            }
        }
    };
}
