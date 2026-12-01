//! Wrapper around the `aoc` command from the aoc-cli crate.
use std::fmt::Display;
use std::fs;
use std::process::{Command, Output, Stdio};

use crate::date::{Day, Part, Year};
use crate::paths;

#[derive(Debug)]
pub enum AocCommandError {
    CommandNotFound,
    CommandNotCallable,
    BadExitStatus(Output),
}

impl Display for AocCommandError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AocCommandError::CommandNotFound => write!(
                f,
                "command \"aoc\" not found or not callable. \
                 Install it with \"cargo install aoc-cli\"."
            ),
            AocCommandError::CommandNotCallable => write!(f, "aoc-cli could not be called."),
            AocCommandError::BadExitStatus(_) => {
                write!(f, "aoc-cli exited with a non-zero status.")
            }
        }
    }
}

impl std::error::Error for AocCommandError {}

pub fn check() -> Result<(), AocCommandError> {
    Command::new("aoc")
        .arg("-V")
        .output()
        .map_err(|_| AocCommandError::CommandNotFound)?;
    Ok(())
}

pub fn read(year: Year, day: Day) -> Result<Output, AocCommandError> {
    let puzzle_path = paths::puzzle_path(year, day);
    create_parent(&puzzle_path);
    let args = build_args(
        "read",
        &[
            "--description-only".into(),
            "--puzzle-file".into(),
            puzzle_path.display().to_string(),
        ],
        year,
        day,
    );
    call_aoc_cli(&args)
}

pub fn download(year: Year, day: Day) -> Result<Output, AocCommandError> {
    let input_path = paths::input_path(year, day);
    let puzzle_path = paths::puzzle_path(year, day);
    create_parent(&input_path);
    create_parent(&puzzle_path);

    let args = build_args(
        "download",
        &[
            "--overwrite".into(),
            "--input-file".into(),
            input_path.display().to_string(),
            "--puzzle-file".into(),
            puzzle_path.display().to_string(),
        ],
        year,
        day,
    );

    let output = call_aoc_cli(&args)?;
    println!("---");
    println!(
        "🎄 Successfully wrote input to \"{}\".",
        paths::show(&input_path)
    );
    println!(
        "🎄 Successfully wrote puzzle to \"{}\".",
        paths::show(&puzzle_path)
    );
    Ok(output)
}

pub fn submit(year: Year, day: Day, part: Part, result: &str) -> Result<Output, AocCommandError> {
    // aoc-cli takes the part and answer after the subcommand.
    let mut args = build_args("submit", &[], year, day);
    args.push(part.to_string());
    args.push(result.to_string());
    call_aoc_cli(&args)
}

fn create_parent(path: &std::path::Path) {
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
}

fn build_args(command: &str, args: &[String], year: Year, day: Day) -> Vec<String> {
    let mut cmd_args = args.to_vec();
    cmd_args.extend([
        "--year".into(),
        year.to_string(),
        "--day".into(),
        day.to_string(),
        command.into(),
    ]);
    cmd_args
}

fn call_aoc_cli(args: &[String]) -> Result<Output, AocCommandError> {
    let output = Command::new("aoc")
        .args(args)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .output()
        .map_err(|_| AocCommandError::CommandNotCallable)?;

    if output.status.success() {
        Ok(output)
    } else {
        Err(AocCommandError::BadExitStatus(output))
    }
}
