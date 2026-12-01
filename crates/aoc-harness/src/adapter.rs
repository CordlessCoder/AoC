//! The batch protocol between `cargo compare` and solver adapters in any language.
//!
//! An adapter reads its whole input from stdin. Without `AOC_BENCH=1` it solves once and prints
//! the answer and a newline, which is what process mode times. With it, the adapter writes:
//!
//! ```text
//! aoc-bench 1
//! input <bytes read> <CRC-32 of those bytes, 8 hex digits>
//! answer <answer length in bytes>
//! <answer bytes>
//! warmup <solves> <nanoseconds>
//! batch <solves per sample>
//! sample <solves> <nanoseconds>      (repeated AOC_BENCH_SAMPLES times)
//! end
//! ```
//!
//! Warmup repeats the solve, untimed for the results, for `AOC_BENCH_WARMUP_MS`. The batch size
//! is the number of solves that the warmup rate says will fill `AOC_BENCH_SAMPLE_MS`, so timer
//! overhead is amortised. Each sample times one batch with a monotonic clock, solving anew every
//! iteration. The `input` line lets the harness check that every adapter saw the same bytes.

use std::io::{self, Read, Write};
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};

use crate::registry::YearDef;

pub const ENV_BATCH: &str = "AOC_BENCH";
pub const ENV_WARMUP_MS: &str = "AOC_BENCH_WARMUP_MS";
pub const ENV_SAMPLE_MS: &str = "AOC_BENCH_SAMPLE_MS";
pub const ENV_SAMPLES: &str = "AOC_BENCH_SAMPLES";
pub const PROTOCOL_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub warmup_ms: u64,
    pub sample_ms: u64,
    pub samples: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            warmup_ms: 500,
            sample_ms: 10,
            samples: 50,
        }
    }
}

impl Settings {
    pub fn from_env() -> Result<Self> {
        let default = Self::default();
        let get = |key: &str, default: u64| -> Result<u64> {
            std::env::var(key).map_or(Ok(default), |value| {
                value
                    .parse()
                    .with_context(|| format!("{key}={value:?} is not a whole number"))
            })
        };
        Ok(Self {
            warmup_ms: get(ENV_WARMUP_MS, default.warmup_ms)?,
            sample_ms: get(ENV_SAMPLE_MS, default.sample_ms)?.max(1),
            samples: u32::try_from(get(ENV_SAMPLES, default.samples.into())?)?.max(1),
        })
    }

    pub fn envs(&self) -> [(&'static str, String); 4] {
        [
            (ENV_BATCH, "1".into()),
            (ENV_WARMUP_MS, self.warmup_ms.to_string()),
            (ENV_SAMPLE_MS, self.sample_ms.to_string()),
            (ENV_SAMPLES, self.samples.to_string()),
        ]
    }
}

/// CRC-32 (IEEE 802.3), as computed by zlib and Python's `zlib.crc32`.
pub fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xEDB8_8320 & (crc & 1).wrapping_neg());
        }
    }
    !crc
}

/// Entry point for `aoc-YYYY adapter <case id>`: the Rust side of the protocol.
pub fn run(def: &YearDef, id: &str) -> Result<()> {
    let (_, case) = def
        .case(id)
        .with_context(|| format!("no case {id} is registered in {}", def.package))?;
    let answer = case
        .answer
        .with_context(|| format!("{id} measures {:?} and produces no answer", case.scope))?;

    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .context("reading the input from stdin")?;

    let mut out = io::stdout().lock();
    let Some(result) = answer(&input) else {
        bail!("{id} returned no answer");
    };
    if std::env::var(ENV_BATCH).as_deref() != Ok("1") {
        writeln!(out, "{result}")?;
        return Ok(());
    }

    let settings = Settings::from_env()?;
    writeln!(out, "aoc-bench {PROTOCOL_VERSION}")?;
    writeln!(out, "input {} {:08x}", input.len(), crc32(input.as_bytes()))?;
    writeln!(out, "answer {}", result.len())?;
    writeln!(out, "{result}")?;

    let warmup = Duration::from_millis(settings.warmup_ms);
    let (mut solves, mut elapsed, mut size) = (0u64, Duration::ZERO, 1u64);
    while elapsed < warmup || solves == 0 {
        elapsed += (case.batch)(&input, size);
        solves += size;
        size = size.saturating_mul(2);
    }
    writeln!(out, "warmup {solves} {}", elapsed.as_nanos())?;

    let per_solve = elapsed.as_secs_f64() / solves as f64;
    let target = Duration::from_millis(settings.sample_ms).as_secs_f64();
    let batch = ((target / per_solve).ceil() as u64).max(1);
    writeln!(out, "batch {batch}")?;
    for _ in 0..settings.samples {
        let took = (case.batch)(&input, batch);
        writeln!(out, "sample {batch} {}", took.as_nanos())?;
    }
    writeln!(out, "end")?;
    Ok(())
}

/// A batch-protocol transcript, as parsed by the harness.
#[derive(Debug, Clone, PartialEq)]
pub struct Transcript {
    pub input_len: usize,
    pub input_crc: u32,
    pub answer: String,
    pub warmup_solves: u64,
    pub warmup_ns: u64,
    pub batch: u64,
    /// `(solves, nanoseconds)` per sample.
    pub samples: Vec<(u64, u64)>,
}

impl Transcript {
    pub fn per_solve_ns(&self) -> Vec<f64> {
        self.samples
            .iter()
            .map(|&(solves, ns)| ns as f64 / solves as f64)
            .collect()
    }

    pub fn total_solves(&self) -> u64 {
        self.samples.iter().map(|&(solves, _)| solves).sum()
    }
}

struct Cursor<'a>(&'a [u8]);

impl<'a> Cursor<'a> {
    fn take(&mut self, len: usize) -> Result<&'a [u8]> {
        ensure!(self.0.len() >= len, "output ended early");
        let (head, tail) = self.0.split_at(len);
        self.0 = tail;
        Ok(head)
    }

    fn line(&mut self) -> Result<&'a str> {
        let end = self
            .0
            .iter()
            .position(|&b| b == b'\n')
            .context("output ended early")?;
        let head = self.take(end)?;
        self.take(1)?;
        std::str::from_utf8(head).context("protocol line is not UTF-8")
    }

    fn fields(&mut self, key: &str, count: usize) -> Result<Vec<&'a str>> {
        let line = self.line()?;
        let mut parts = line.split(' ');
        ensure!(
            parts.next() == Some(key),
            "expected a `{key}` line, got {line:?}"
        );
        let values: Vec<&str> = parts.collect();
        ensure!(values.len() == count, "malformed `{key}` line {line:?}");
        Ok(values)
    }
}

pub fn parse(stdout: &[u8]) -> Result<Transcript> {
    let mut out = Cursor(stdout);
    let header = out.line()?;
    ensure!(
        header == format!("aoc-bench {PROTOCOL_VERSION}"),
        "expected `aoc-bench {PROTOCOL_VERSION}`, got {header:?}"
    );
    let input = out.fields("input", 2)?;
    let answer_len: usize = out.fields("answer", 1)?[0].parse()?;
    let answer =
        String::from_utf8(out.take(answer_len)?.to_vec()).context("answer is not UTF-8")?;
    ensure!(
        out.take(1)? == b"\n",
        "answer is longer than its declared length"
    );
    let warmup = out.fields("warmup", 2)?;
    let batch: u64 = out.fields("batch", 1)?[0].parse()?;
    let mut samples = Vec::new();
    loop {
        if out.0.starts_with(b"end\n") {
            break;
        }
        let sample = out.fields("sample", 2)?;
        samples.push((sample[0].parse()?, sample[1].parse()?));
    }
    ensure!(!samples.is_empty(), "no samples");
    ensure!(
        samples.iter().all(|&(solves, _)| solves > 0),
        "a sample has no solves"
    );
    Ok(Transcript {
        input_len: input[0].parse()?,
        input_crc: u32::from_str_radix(input[1], 16)?,
        answer,
        warmup_solves: warmup[0].parse()?,
        warmup_ns: warmup[1].parse()?,
        batch,
        samples,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc32_matches_zlib() {
        assert_eq!(crc32(b""), 0);
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn parses_multiline_answer() {
        let text = b"aoc-bench 1\ninput 5 cbf43926\nanswer 7\nab\ncd e\nwarmup 10 1000\nbatch 4\nsample 4 400\nsample 4 420\nend\n";
        let transcript = parse(text).unwrap();
        assert_eq!(transcript.answer, "ab\ncd e");
        assert_eq!(transcript.input_crc, 0xCBF4_3926);
        assert_eq!(transcript.per_solve_ns(), vec![100.0, 105.0]);
        assert_eq!(transcript.total_solves(), 8);
    }

    #[test]
    fn rejects_truncated_output() {
        assert!(parse(b"aoc-bench 1\ninput 5 0\nanswer 3\n12").is_err());
        assert!(parse(b"aoc-bench 1\ninput 5 0\nanswer 1\n1\nwarmup 1 1\nbatch 1\nend\n").is_err());
    }
}
