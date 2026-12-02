//! `cargo scaffold`: a new day module wired into its year package. The first day of a year also
//! creates the package, which the workspace's `years/*` member glob picks up.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

use anyhow::{Context, Result, bail};
use aoc_harness::config::Config;
use aoc_harness::{Day, Year, answers, paths};

const DAY_TEMPLATE: &str = include_str!("../../../templates/day.rs");
const YEAR_FILES: [(&str, &str); 5] = [
    (
        "Cargo.toml",
        include_str!("../../../templates/year/Cargo.toml"),
    ),
    ("src/lib.rs", include_str!("../../../templates/year/lib.rs")),
    (
        "src/main.rs",
        include_str!("../../../templates/year/main.rs"),
    ),
    (
        "benches/instructions.rs",
        include_str!("../../../templates/year/instructions.rs"),
    ),
    (
        "benches/walltime.rs",
        include_str!("../../../templates/year/walltime.rs"),
    ),
];

pub fn scaffold(config: &Config, year: Year, day: Day, overwrite: bool) -> Result<()> {
    config.check_day(year, day)?;
    let dir = paths::year_dir(year);
    if !dir.join("Cargo.toml").is_file() {
        create_year(&dir, year)?;
    }

    let module = day.module();
    let module_path = dir.join("src").join(format!("{module}.rs"));
    let mut options = OpenOptions::new();
    options.write(true).truncate(true);
    if overwrite {
        options.create(true);
    } else {
        options.create_new(true);
    }
    let mut file = options
        .open(&module_path)
        .with_context(|| format!("creating {}", paths::show(&module_path)))?;
    file.write_all(
        DAY_TEMPLATE
            .replace("%DAY_NUMBER%", &day.get().to_string())
            .as_bytes(),
    )?;
    println!("Created module file \"{}\"", paths::show(&module_path));

    let lib_path = dir.join("src/lib.rs");
    let lib = fs::read_to_string(&lib_path)?;
    let wired = wire_day(&lib, day)
        .with_context(|| format!("adding {module} to {}", paths::show(&lib_path)))?;
    if wired != lib {
        fs::write(&lib_path, wired)?;
        println!("Registered {module} in \"{}\"", paths::show(&lib_path));
    }

    let example_path = paths::example_path(year, day, None);
    fs::create_dir_all(example_path.parent().expect("example has a directory"))?;
    if !example_path.exists() {
        fs::write(&example_path, "")?;
        println!(
            "Created empty example file \"{}\"",
            paths::show(&example_path)
        );
    }

    let answers_path = answers::path(year);
    let answers = fs::read_to_string(&answers_path).unwrap_or_default();
    let with_day = add_answers_table(&answers, day);
    if with_day != answers {
        fs::write(&answers_path, with_day)?;
        println!(
            "Added [{module}] to \"{}\"; record the example's answers there",
            paths::show(&answers_path)
        );
    }

    println!("---");
    println!("🎄 Type `cargo solve {day} --year {year}` to run your solution.");
    Ok(())
}

fn create_year(dir: &Path, year: Year) -> Result<()> {
    for (path, template) in YEAR_FILES {
        let path = dir.join(path);
        fs::create_dir_all(path.parent().expect("template paths have a directory"))?;
        fs::write(&path, template.replace("%YEAR%", &year.to_string()))?;
    }
    println!("Created package \"aoc-{year}\" in \"{}\"", paths::show(dir));
    Ok(())
}

/// Adds `pub mod dayNN;` and the registry entry `N => dayNN [],` to a year's `lib.rs`, each in
/// day order. A day already present is left as it is.
fn wire_day(lib: &str, day: Day) -> Result<String> {
    let module = day.module();
    let mut lines: Vec<String> = lib.lines().map(str::to_owned).collect();

    let declaration = format!("pub mod {module};");
    if !lines.iter().any(|line| line.trim() == declaration) {
        let existing: Vec<usize> = (0..lines.len())
            .filter(|&i| module_of_declaration(&lines[i]).is_some())
            .collect();
        let index = match existing.iter().find(|&&i| {
            module_of_declaration(&lines[i]).is_some_and(|other| other > module.as_str())
        }) {
            Some(&before) => before,
            None => match existing.last() {
                Some(&last) => last + 1,
                // First day: after the crate doc comment and any other module declarations.
                None => {
                    let after = lines
                        .iter()
                        .rposition(|line| line.starts_with("//!") || line.starts_with("pub mod "))
                        .map_or(0, |i| i + 1);
                    lines.insert(after, String::new());
                    after + 1
                }
            },
        };
        lines.insert(index, declaration);
    }

    let start = lines
        .iter()
        .position(|line| line.trim() == "days: [")
        .context("no `days: [` line in the registry")?;
    // Entries can span lines and carry `#[cfg(...)]` cases, so the list ends where the bracket
    // depth opened by `days: [` returns to zero, and only lines at depth one start an entry.
    let mut depth = 1;
    let mut entries = Vec::new();
    let mut end = None;
    for (i, line) in lines.iter().enumerate().skip(start + 1) {
        if depth == 1 && registry_day(line).is_some() {
            entries.push(i);
        }
        depth += line.matches('[').count();
        depth = depth
            .checked_sub(line.matches(']').count())
            .context("unbalanced brackets in the registry's days")?;
        if depth == 0 {
            end = Some(i);
            break;
        }
    }
    let end = end.context("no `]` closing the registry's days")?;
    let already = entries
        .iter()
        .any(|&i| registry_day(&lines[i]) == Some(day.get()));
    if !already {
        let indent = lines[start].len() - lines[start].trim_start().len() + 4;
        let entry = format!("{:indent$}{} => {module} [],", "", day.get());
        let position = entries
            .into_iter()
            .find(|&i| registry_day(&lines[i]).is_some_and(|other| other > day.get()))
            .unwrap_or(end);
        lines.insert(position, entry);
    }

    if lines.iter().filter(|line| line.trim() == "days: [").count() != 1 {
        bail!("expected exactly one registry");
    }
    let mut out = lines.join("\n");
    out.push('\n');
    Ok(out)
}

/// Adds an empty `[dayNN]` table to an example answers file, in day order. A day that already
/// has a table, or inline examples (`[[dayNN.examples]]`), is left as it is.
fn add_answers_table(text: &str, day: Day) -> String {
    let header = |line: &str| -> Option<u8> {
        let name = line.trim().strip_prefix('[')?.trim_start_matches('[');
        name.split(['.', ']'])
            .next()?
            .strip_prefix("day")?
            .parse()
            .ok()
    };
    let mut lines: Vec<&str> = text.lines().collect();
    if lines.iter().any(|line| header(line) == Some(day.get())) {
        return text.to_owned();
    }
    let table = format!("[{}]", day.module());
    match lines
        .iter()
        .position(|line| header(line).is_some_and(|other| other > day.get()))
    {
        Some(at) => {
            lines.insert(at, "");
            lines.insert(at, &table);
        }
        None => {
            if lines.last().is_some_and(|line| !line.trim().is_empty()) {
                lines.push("");
            }
            lines.push(&table);
        }
    }
    let mut out = lines.join("\n");
    out.push('\n');
    out
}

fn module_of_declaration(line: &str) -> Option<&str> {
    let name = line.strip_prefix("pub mod ")?.strip_suffix(';')?;
    (name.len() == 5 && name.starts_with("day")).then_some(name)
}

fn registry_day(line: &str) -> Option<u8> {
    line.trim().split_once(" => ")?.0.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRESH: &str = include_str!("../../../templates/year/lib.rs");

    #[test]
    fn wires_days_in_order() {
        let fresh = FRESH.replace("%YEAR%", "2031");
        let day = |d| Day::new(d).unwrap();
        let one = wire_day(&fresh, day(3)).unwrap();
        let two = wire_day(&one, day(1)).unwrap();
        let three = wire_day(&two, day(12)).unwrap();
        assert_eq!(
            wire_day(&three, day(12)).unwrap(),
            three,
            "wiring twice changes nothing"
        );

        let mods: Vec<&str> = three.lines().filter(|l| l.starts_with("pub mod")).collect();
        assert_eq!(mods, ["pub mod day01;", "pub mod day03;", "pub mod day12;"]);
        let entries: Vec<&str> = three
            .lines()
            .map(str::trim)
            .filter(|l| l.contains(" => day"))
            .collect();
        assert_eq!(
            entries,
            ["1 => day01 [],", "3 => day03 [],", "12 => day12 [],"]
        );
    }

    #[test]
    fn answers_tables_go_in_day_order() {
        let day = |d| Day::new(d).unwrap();
        let first = add_answers_table("", day(3));
        assert_eq!(first, "[day03]\n");
        let both = add_answers_table(&first, day(1));
        assert_eq!(both, "[day01]\n\n[day03]\n");
        let recorded = "[day01]\npart1 = \"3\"\n";
        let three = add_answers_table(recorded, day(3));
        assert_eq!(three, "[day01]\npart1 = \"3\"\n\n[day03]\n");
        assert_eq!(
            add_answers_table(&three, day(1)),
            three,
            "existing table left alone"
        );
        let inline = "[day01]\npart1 = \"3\"\n\n[[day01.examples]]\ninput = \"x\"\npart1 = \"1\"\n\n[[day04.examples]]\ninput = \"y\"\npart1 = \"2\"\n";
        assert_eq!(add_answers_table(inline, day(4)), inline);
        assert_eq!(
            add_answers_table(inline, day(2)),
            inline.replace("[[day04", "[day02]\n\n[[day04")
        );
    }

    #[test]
    fn keeps_existing_registry_entries() {
        let lib = "pub mod day01;\n\nmacro_rules! registry {\n    days: [\n        1 => day01 [part1(1) = part_one],\n    ],\n}\n";
        let wired = wire_day(lib, Day::new(2).unwrap()).unwrap();
        assert!(wired.contains("1 => day01 [part1(1) = part_one],\n        2 => day02 [],"));
        assert!(wired.starts_with("pub mod day01;\npub mod day02;\n"));
    }

    #[test]
    fn wires_around_multi_line_entries() {
        let lib = "pub mod day01;\npub mod day03;\n\nmacro_rules! registry {\n    days: [\n        1 => day01 [\n            part1(1) = part_one,\n            #[cfg(feature = \"nightly\")]\n            simd(1) = simd,\n        ],\n        3 => day03 [\n            part1(1) = part_one,\n        ],\n    ],\n}\n";
        let day = |d| Day::new(d).unwrap();
        let two = wire_day(lib, day(2)).unwrap();
        assert!(two.contains("            simd(1) = simd,\n        ],\n        2 => day02 [],\n        3 => day03 [\n"));
        let four = wire_day(&two, day(4)).unwrap();
        assert!(four.contains(
            "            part1(1) = part_one,\n        ],\n        4 => day04 [],\n    ],\n}\n"
        ));
        assert_eq!(wire_day(&four, day(4)).unwrap(), four);
    }
}
