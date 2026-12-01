//! Where the workspace keeps inputs, examples, puzzles and year packages.
//!
//! The root is found from `AOC_ROOT`, else by walking up from the current directory to the
//! directory holding `aoc.toml`, else from where this crate was built. Inputs live under
//! `AOC_DATA_DIR` when set, else `<root>/data`; setting it points every command and benchmark at
//! a disposable fixture tree.

use std::fmt::Display;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::OnceLock;
use std::{env, fs, io};

use crate::date::{Day, Part, Year};

pub fn root() -> &'static Path {
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    ROOT.get_or_init(|| {
        if let Some(root) = env::var_os("AOC_ROOT") {
            return PathBuf::from(root);
        }
        if let Ok(cwd) = env::current_dir()
            && let Some(found) = cwd.ancestors().find(|dir| dir.join("aoc.toml").is_file())
        {
            return found.to_path_buf();
        }
        let built = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        built.canonicalize().unwrap_or(built)
    })
}

pub fn data_dir() -> PathBuf {
    env::var_os("AOC_DATA_DIR").map_or_else(|| root().join("data"), PathBuf::from)
}

/// Cargo's target directory, honouring `CARGO_TARGET_DIR`.
pub fn target_dir() -> PathBuf {
    env::var_os("CARGO_TARGET_DIR").map_or_else(|| root().join("target"), PathBuf::from)
}

pub fn year_dir(year: Year) -> PathBuf {
    root().join("years").join(year.to_string())
}

pub fn package(year: Year) -> String {
    format!("aoc-{year}")
}

pub fn input_path(year: Year, day: Day) -> PathBuf {
    data_dir()
        .join("inputs")
        .join(year.to_string())
        .join(format!("{day}.txt"))
}

pub fn puzzle_path(year: Year, day: Day) -> PathBuf {
    data_dir()
        .join("puzzles")
        .join(year.to_string())
        .join(format!("{day}.md"))
}

/// `DD-P.txt` when that part has its own example, else `DD.txt`.
pub fn example_path(year: Year, day: Day, part: Option<Part>) -> PathBuf {
    let dir = data_dir().join("examples").join(year.to_string());
    if let Some(part) = part {
        let per_part = dir.join(format!("{day}-{part}.txt"));
        if per_part.is_file() {
            return per_part;
        }
    }
    dir.join(format!("{day}.txt"))
}

/// Expected answer for a real input, kept out of Git: `data/answers/YYYY/DD-P.txt`.
pub fn answer_path(year: Year, day: Day, part: Part) -> PathBuf {
    data_dir()
        .join("answers")
        .join(year.to_string())
        .join(format!("{day}-{part}.txt"))
}

/// Path relative to the workspace root, for messages.
pub fn show(path: &Path) -> String {
    path.strip_prefix(root())
        .unwrap_or(path)
        .display()
        .to_string()
}

/// Which input a run uses. `AOC_INPUT=example` switches benchmarks to examples, which is how CI
/// checks the benchmark plumbing without private inputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, clap::ValueEnum)]
pub enum InputKind {
    #[default]
    Real,
    Example,
}

impl InputKind {
    pub fn from_env() -> Result<Self, String> {
        match env::var("AOC_INPUT") {
            Ok(value) => value.parse(),
            Err(_) => Ok(Self::Real),
        }
    }

    pub fn path(self, year: Year, day: Day, part: Option<Part>) -> PathBuf {
        match self {
            Self::Real => input_path(year, day),
            Self::Example => example_path(year, day, part),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Real => "real",
            Self::Example => "example",
        }
    }
}

impl FromStr for InputKind {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "real" | "input" => Ok(Self::Real),
            "example" => Ok(Self::Example),
            other => Err(format!(
                "unknown input kind {other:?}; expected real or example"
            )),
        }
    }
}

/// A puzzle input or example that could not be read, with the command that fixes it.
#[derive(Debug)]
pub struct InputError {
    pub year: Year,
    pub day: Day,
    pub kind: InputKind,
    pub path: PathBuf,
    pub source: io::Error,
}

impl Display for InputError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self {
            year,
            day,
            kind,
            path,
            source,
        } = self;
        let path = show(path);
        match (kind, source.kind()) {
            (InputKind::Real, io::ErrorKind::NotFound) => write!(
                f,
                "no puzzle input for {year} day {day} at {path}\n  \
                 fetch it with `cargo download {day} --year {year}`, or save it there by hand"
            ),
            (InputKind::Real, io::ErrorKind::UnexpectedEof) => write!(
                f,
                "the puzzle input for {year} day {day} at {path} is empty\n  \
                 fetch it with `cargo download {day} --year {year}`"
            ),
            (InputKind::Example, io::ErrorKind::NotFound) => write!(
                f,
                "no example for {year} day {day} at {path}\n  \
                 paste the example from the puzzle text into that file"
            ),
            _ => write!(f, "reading {path}: {source}"),
        }
    }
}

impl std::error::Error for InputError {}

/// Reads an input or example. An empty puzzle input is an error, since an interrupted download
/// leaves one behind; an empty example is not, so a freshly scaffolded day's stub tests pass.
pub fn read(
    year: Year,
    day: Day,
    part: Option<Part>,
    kind: InputKind,
) -> Result<String, InputError> {
    let path = kind.path(year, day, part);
    let error = |source| InputError {
        year,
        day,
        kind,
        path: path.clone(),
        source,
    };
    let text = fs::read_to_string(&path).map_err(error)?;
    if text.is_empty() && kind == InputKind::Real {
        return Err(error(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "file is empty",
        )));
    }
    Ok(text)
}
