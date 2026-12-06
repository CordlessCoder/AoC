use std::path::{Component, Path, PathBuf};

use aoc_harness::provenance::Provenance;
use aoc_harness::registry::Scope;
use aoc_harness::snapshot::{
    CaseSnapshot, ComparisonResult, ComparisonRun, ComparisonSnapshot, DaySnapshot, ImplResult,
    Instructions, Mode, RunInfo, Status, Walltime, YearSnapshot,
};
use aoc_harness::stats::Summary;

use super::*;

fn run(revision: &str) -> RunInfo {
    RunInfo {
        provenance: Provenance {
            revision: revision.into(),
            dirty: revision == "dirty",
            date: "2026-12-01".into(),
            machine: "Test CPU".into(),
        },
        toolchain: "rustc 1.0.0".into(),
        profile: "bench".into(),
        features: "default_features".into(),
        input: "real".into(),
    }
}

fn timed(ns: f64, revision: &str) -> Option<Walltime> {
    Some(Walltime {
        estimate_ns: ns,
        lower_ns: ns * 0.98,
        upper_ns: ns * 1.03,
        confidence: 0.95,
        statistic: "slope".into(),
        run: run(revision),
    })
}

fn case(name: &str, part: Option<u8>, walltime: Option<Walltime>) -> CaseSnapshot {
    CaseSnapshot {
        name: name.into(),
        part,
        scope: if part.is_some() {
            Scope::Part
        } else {
            Scope::Parse
        },
        walltime,
        instructions: None,
    }
}

fn day(day: u8, cases: Vec<CaseSnapshot>) -> DaySnapshot {
    DaySnapshot {
        day,
        module: format!("day{day:02}"),
        source: format!("years/2031/src/day{day:02}.rs"),
        cases,
    }
}

fn year_fixture() -> YearSnapshot {
    let mut counted = case("part1", Some(1), timed(1_500.0, "abc"));
    counted.instructions = Some(Instructions {
        instructions: 1_234_567,
        cold_estimated_cycles: Some(2_000_000),
        warm_estimated_cycles: Some(1_500_000),
        run: run("abc"),
    });
    YearSnapshot {
        schema: 1,
        year: 2031,
        days: vec![
            day(
                1,
                vec![counted, case("part2", Some(2), timed(25_000.0, "abc"))],
            ),
            // Part 2 registered but never measured; no part 2 case at all on day 3.
            day(
                2,
                vec![
                    case("part1", Some(1), timed(400.0, "dirty")),
                    case("part2", Some(2), None),
                ],
            ),
            day(
                3,
                vec![
                    case("part1", Some(1), timed(9_000_000.0, "abc")),
                    case("parse", None, timed(80.0, "abc")),
                ],
            ),
        ],
    }
}

#[test]
fn legacy_cycles_load_as_cold_only() {
    let legacy = serde_json::json!({
        "instructions": 100,
        "estimated_cycles": 500,
        "run": run("abc"),
    });
    let instructions: Instructions = serde_json::from_value(legacy).unwrap();
    assert_eq!(instructions.cold_estimated_cycles, Some(500));
    assert_eq!(instructions.warm_estimated_cycles, None);

    let migrated = serde_json::to_value(instructions).unwrap();
    assert_eq!(migrated["cold_estimated_cycles"], 500);
    assert!(migrated.get("warm_estimated_cycles").is_none());
    assert!(migrated.get("estimated_cycles").is_none());
}

fn implementation(id: &str, status: Status, median: Option<f64>) -> ImplResult {
    ImplResult {
        id: id.into(),
        language: "Lang".into(),
        toolchain: "tool 1.0".into(),
        flags: None,
        status,
        reason: (status != Status::Ok).then(|| "because".into()),
        time_ns: median.map(|m| Summary {
            median: m,
            q1: m * 0.95,
            q3: m * 1.1,
            min: m * 0.9,
            max: m * 1.3,
            samples: 50,
        }),
        solves: median.map(|_| 1000),
        note: (id == "slow").then(|| "A note.".into()),
    }
}

fn comparison_fixture() -> ComparisonSnapshot {
    ComparisonSnapshot {
        schema: 1,
        year: 2031,
        day: 1,
        results: vec![ComparisonResult {
            part: 1,
            mode: Mode::Solver,
            reference: Some("ref".into()),
            run: ComparisonRun {
                provenance: run("abc").provenance,
                input: "real".into(),
                input_digest: "sha256:0123456789abcdef0123".into(),
                settings: vec![("samples".into(), "50".into())],
            },
            implementations: vec![
                implementation("slow", Status::Ok, Some(2_000_000.0)),
                implementation("ref", Status::Ok, Some(7_500.0)),
                implementation("fast", Status::Ok, Some(1_800.0)),
                implementation("broken", Status::Failed, None),
                implementation("missing", Status::Unavailable, None),
            ],
        }],
    }
}

fn inputs() -> Inputs {
    Inputs {
        packages: vec![2030, 2031],
        years: vec![year_fixture()],
        comparisons: vec![comparison_fixture()],
        readme: format!("# Title\n\nIntro.\n\n{README_START}\nold table\n{README_END}\n\nOutro.\n"),
    }
}

#[test]
fn regeneration_is_byte_for_byte_stable() {
    let first = render(&inputs()).unwrap();
    let second = render(&inputs()).unwrap();
    assert_eq!(first, second);
    // Feeding the generated README back in changes nothing.
    let again = render(&Inputs {
        readme: first[Path::new("README.md")].clone(),
        ..inputs()
    })
    .unwrap();
    assert_eq!(first, again);
}

#[test]
fn readme_keeps_the_text_around_the_table() {
    let outputs = render(&inputs()).unwrap();
    let readme = &outputs[Path::new("README.md")];
    assert!(readme.starts_with("# Title\n\nIntro.\n\n"));
    assert!(readme.ends_with(&format!("{README_END}\n\nOutro.\n")));
    assert!(!readme.contains("old table"));
    assert!(readme.contains("| 2031 | 3 | 4 of 5 | 1 of 5 | [2031](reports/2031/README.md) | [day 1](reports/2031/day01.md) |"));
    assert!(readme.contains("| 2030 | – | none | none | – | – |"));
}

#[test]
fn missing_measurements_never_read_as_zero() {
    let outputs = render(&inputs()).unwrap();
    let year = &outputs[Path::new("reports/2031/README.md")];
    assert!(
        year.contains(
            "| [Day 2](../../years/2031/src/day02.rs) | 400 ns (392–412) | not measured |"
        )
    );
    assert!(year.contains(
        "| [Day 3](../../years/2031/src/day03.rs) | 9.00 ms (8.82–9.27) | not benchmarked |"
    ));
    assert!(year.contains("4 of 5 benchmarked parts measured"));
    assert!(year.contains(
        "| 1 | 1,234,567 | not measured | 2,000,000 | 1,500,000 | not measured | not measured |"
    ));
    let comparison = &outputs[Path::new("reports/2031/day01.md")];
    assert!(comparison.contains("| broken | Lang | failed | because |"));
    assert!(comparison.contains("| missing | Lang | unavailable | because |"));
    for text in outputs.values() {
        assert!(
            !text.contains(" 0 ns") && !text.contains(">0.00 ns<"),
            "a zero time slipped in"
        );
    }
    let chart = &outputs[Path::new("reports/2031/day01-part1-solver.svg")];
    assert!(!chart.contains("broken") && !chart.contains("missing"));
    assert!(chart.contains("Not shown: 1 failed, 1 unavailable. See the table."));
}

#[test]
fn charts_show_the_numbers_in_the_tables() {
    let outputs = render(&inputs()).unwrap();
    let table = &outputs[Path::new("reports/2031/day01.md")];
    let chart = &outputs[Path::new("reports/2031/day01-part1-solver.svg")];
    let ranked_order = ["fast", "ref", "slow"];
    for (rank, (id, median)) in ranked_order
        .iter()
        .zip(["1.80 µs", "7.50 µs", "2.00 ms"])
        .enumerate()
    {
        assert!(
            table.contains(&format!(
                "| {} | {id} | Lang | tool 1.0 |  | {median} |",
                rank + 1
            )),
            "{id}"
        );
        assert!(chart.contains(&format!(">{median}<")), "{id} in chart");
    }
    assert!(table.contains("| 4.17× |"), "speedup of fast against ref");
    let year_chart = &outputs[Path::new("reports/2031/slowest.svg")];
    let year = &outputs[Path::new("reports/2031/README.md")];
    for (label, value) in [
        ("Day 3 part 1", "9.00 ms"),
        ("Day 1 part 2", "25.0 µs"),
        ("Day 2 part 1", "400 ns"),
    ] {
        assert!(
            year_chart.contains(&format!(">{label}<"))
                && year_chart.contains(&format!(">{value}<"))
        );
        assert!(year.contains(value));
    }
    // Slowest first.
    let at = |label: &str| year_chart.find(&format!(">{label}<")).unwrap();
    assert!(at("Day 3 part 1") < at("Day 1 part 2") && at("Day 1 part 2") < at("Day 2 part 1"));
}

#[test]
fn several_runs_are_attributed_to_their_cases() {
    let outputs = render(&inputs()).unwrap();
    let year = &outputs[Path::new("reports/2031/README.md")];
    assert!(year.contains("- day02/part1: `dirty` with uncommitted changes, 2026-12-01"));
}

fn normalise(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other),
        }
    }
    out
}

#[test]
fn links_resolve_from_where_they_are_written() {
    let outputs = render(&inputs()).unwrap();
    let year = year_fixture();
    let sources: Vec<PathBuf> = year.days.iter().map(|d| PathBuf::from(&d.source)).collect();
    let link = regex::Regex::new(r"\]\(([^)#]+)\)").unwrap();
    let mut checked = 0;
    for (path, text) in &outputs {
        if path.extension().is_none_or(|ext| ext != "md") {
            continue;
        }
        let dir = path.parent().unwrap();
        for captures in link.captures_iter(text) {
            let target = normalise(&dir.join(&captures[1]));
            assert!(
                outputs.contains_key(&target) || sources.contains(&target),
                "{} links to missing {}",
                path.display(),
                target.display()
            );
            checked += 1;
        }
    }
    assert!(checked >= 10, "only {checked} links checked");
}
