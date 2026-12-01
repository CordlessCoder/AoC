//! Advent of Code %YEAR%.

/// Every day here is solved by `cargo solve` and `cargo all`. The bracketed cases are the ones
/// `cargo time` and the benchmark targets measure; see `aoc_harness::registry`.
#[macro_export]
macro_rules! registry {
    ($then:path) => {
        $then! {
            krate: $crate,
            year: %YEAR%,
            days: [
            ],
        }
    };
}

registry!(aoc_harness::define_year);
