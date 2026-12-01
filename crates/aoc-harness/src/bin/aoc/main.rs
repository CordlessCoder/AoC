//! `aoc`: the command behind `cargo today`, `cargo solve` and the other aliases in
//! `.cargo/config.toml`.

mod compare;
mod dispatch;
mod instructions;
mod report;
mod scaffold;

use std::process::ExitCode;

use anyhow::{Context, Result, bail};
use aoc_harness::config::Config;
use aoc_harness::paths::InputKind;
use aoc_harness::{Day, Part, Year, aoc_cli, date};
use clap::{Args, Parser, Subcommand};

use dispatch::{Build, Profile};

#[derive(Parser)]
#[command(
    name = "aoc",
    about = "Advent of Code workspace harness",
    max_term_width = 100
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Args, Clone, Copy)]
pub(crate) struct YearArg {
    /// Event year. Defaults to AOC_YEAR, then to default_year in aoc.toml.
    #[arg(long, short)]
    pub(crate) year: Option<Year>,
}

#[derive(Args, Clone)]
pub(crate) struct FeatureArgs {
    /// Features of the year package to enable.
    #[arg(short = 'F', long = "features", value_delimiter = ',')]
    features: Vec<String>,
    /// Features to enable only when building with --release. The cargo aliases use this so that
    /// debug runs keep the checked code paths.
    #[arg(long = "release-features", value_delimiter = ',', hide = true)]
    release_features: Vec<String>,
}

#[derive(Subcommand)]
enum Command {
    /// Scaffold, download and read today's puzzle.
    Today,
    /// Create a day module, wire it into its year package, and create the package if needed.
    Scaffold {
        day: Day,
        #[command(flatten)]
        year: YearArg,
        /// Also download the input and puzzle text.
        #[arg(long)]
        download: bool,
        /// Replace an existing day module.
        #[arg(long)]
        overwrite: bool,
    },
    /// Download the input and puzzle text with aoc-cli.
    Download {
        day: Day,
        #[command(flatten)]
        year: YearArg,
    },
    /// Show the puzzle text with aoc-cli.
    Read {
        day: Day,
        #[command(flatten)]
        year: YearArg,
    },
    /// Solve both parts of a day.
    Solve {
        day: Day,
        #[command(flatten)]
        year: YearArg,
        #[command(flatten)]
        features: FeatureArgs,
        /// Build optimised.
        #[arg(long)]
        release: bool,
        /// Profile heap use with dhat.
        #[arg(long)]
        dhat: bool,
        /// Submit this part's answer.
        #[arg(long)]
        submit: Option<Part>,
        #[arg(long, value_enum, default_value_t)]
        input: InputKind,
    },
    /// Solve every registered day of a year.
    All {
        #[command(flatten)]
        year: YearArg,
        #[command(flatten)]
        features: FeatureArgs,
        #[arg(long)]
        release: bool,
        #[arg(long, value_enum, default_value_t)]
        input: InputKind,
    },
    /// Time registered cases with Criterion. Without a day or --all, times cases that have no
    /// stored result.
    Time {
        day: Option<Day>,
        #[command(flatten)]
        year: YearArg,
        #[command(flatten)]
        features: FeatureArgs,
        #[arg(long)]
        all: bool,
        /// Store the results in reports/data and regenerate the reports.
        #[arg(long)]
        store: bool,
        #[arg(long, value_enum, default_value_t)]
        input: InputKind,
    },
    /// Count instructions with Gungraun (Callgrind).
    Instructions(instructions::Args),
    /// Compare implementations of one puzzle across languages.
    Compare(compare::Args),
    /// Regenerate reports from the snapshots in reports/data.
    Report {
        /// Fail if a generated file is out of date instead of writing it.
        #[arg(long)]
        check: bool,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli.command) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(command: Command) -> Result<ExitCode> {
    let config = Config::load()?;
    let resolve = |year: YearArg| config.year(year.year);
    match command {
        Command::Today => {
            let (year, day) = date::release_date_today()
                .context("`today` works during December; use `scaffold` with a day")?;
            let days = config.event_days(year);
            let Some(day) = Day::new(day).filter(|day| day.get() <= days) else {
                bail!(
                    "{year} has {days} puzzles and today is December {day}; \
                     use `scaffold` with a day"
                );
            };
            scaffold::scaffold(&config, year, day, false)?;
            download(year, day)?;
            aoc_cli::read(year, day)?;
        }
        Command::Scaffold {
            day,
            year,
            download: fetch,
            overwrite,
        } => {
            let year = resolve(year)?;
            scaffold::scaffold(&config, year, day, overwrite)?;
            if fetch {
                download(year, day)?;
            }
        }
        Command::Download { day, year } => {
            let year = resolve(year)?;
            config.check_day(year, day)?;
            download(year, day)?;
        }
        Command::Read { day, year } => {
            let year = resolve(year)?;
            config.check_day(year, day)?;
            aoc_cli::check()?;
            aoc_cli::read(year, day)?;
        }
        Command::Solve {
            day,
            year,
            features,
            release,
            dhat,
            submit,
            input,
        } => {
            let year = resolve(year)?;
            config.check_day(year, day)?;
            let build = if dhat {
                let mut features = features.features;
                features.push("dhat-heap".into());
                Build {
                    profile: Profile::Dhat,
                    features,
                    quiet: false,
                }
            } else {
                features.build(release, false)
            };
            let mut args = vec!["solve".into(), day.to_string(), input_arg(input)];
            if let Some(part) = submit {
                args.extend(["--submit".into(), part.to_string()]);
            }
            return dispatch::run_year(year, &build, &args);
        }
        Command::All {
            year,
            features,
            release,
            input,
        } => {
            let year = resolve(year)?;
            let build = features.build(release, true);
            return dispatch::run_year(year, &build, &["all".into(), input_arg(input)]);
        }
        Command::Time {
            day,
            year,
            features,
            all,
            store,
            input,
        } => {
            let year = resolve(year)?;
            let mut args = vec!["time".to_owned(), input_arg(input)];
            if let Some(day) = day {
                config.check_day(year, day)?;
                args.extend(["--day".into(), day.to_string()]);
            }
            if all {
                args.push("--all".into());
            }
            if store {
                args.push("--store".into());
            }
            let build = Build {
                profile: Profile::Bench,
                features: features.all(),
                quiet: true,
            };
            let code = dispatch::run_year(year, &build, &args)?;
            if store && code == ExitCode::SUCCESS {
                return report::generate(false);
            }
            return Ok(code);
        }
        Command::Instructions(args) => return instructions::run(&config, args),
        Command::Compare(args) => return compare::run(&config, args),
        Command::Report { check } => return report::generate(check),
    }
    Ok(ExitCode::SUCCESS)
}

fn download(year: Year, day: Day) -> Result<()> {
    aoc_cli::check()?;
    aoc_cli::download(year, day)?;
    Ok(())
}

fn input_arg(input: InputKind) -> String {
    format!("--input={}", input.as_str())
}

impl FeatureArgs {
    fn all(self) -> Vec<String> {
        let mut features = self.features;
        features.extend(self.release_features);
        features
    }

    fn build(self, release: bool, quiet: bool) -> Build {
        if release {
            Build {
                profile: Profile::Release,
                features: self.all(),
                quiet,
            }
        } else {
            Build {
                profile: Profile::Dev,
                features: self.features,
                quiet,
            }
        }
    }
}
