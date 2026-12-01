//! Shared Advent of Code harness. Year packages use the registry, runner and benchmark helpers;
//! the `aoc` binary in this package is the command-line front end behind the cargo aliases.

pub mod adapter;
pub mod answers;
pub mod aoc_cli;
pub mod bench;
pub mod config;
pub mod date;
pub mod paths;
pub mod provenance;
pub mod registry;
pub mod runner;
pub mod snapshot;
pub mod stats;
pub mod walltime;

pub use date::{Day, Part, Year};

#[doc(hidden)]
pub use pastey as __pastey;

#[cfg(feature = "dhat-heap")]
pub use dhat;
