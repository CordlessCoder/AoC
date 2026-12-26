//! 2022 day 4, from AoC2022.

use std::{num::ParseIntError, str::FromStr};

pub fn part_one(input: &str) -> Option<u16> {
    Some(star1(input))
}

pub fn part_two(input: &str) -> Option<u16> {
    Some(star2(input))
}

fn star1(input: &str) -> u16 {
    input
        .lines()
        .map(|line| {
            let (first, second) = line
                .split_once(',')
                .expect("Failed to find a comma in line of input. Is there a trailing newline?");
            let out: (SectionRange, SectionRange) =
                (first.parse().unwrap(), second.parse().unwrap());
            out
        })
        .fold(0, |acc, (lhs, rhs)| {
            acc + lhs.contains_or_is_contained(rhs) as u16
        })
}

fn star2(input: &str) -> u16 {
    input
        .lines()
        .map(|line| {
            let (first, second) = line
                .split_once(',')
                .expect("Failed to find a comma in line of input. Is there a trailing newline?");
            let out: (SectionRange, SectionRange) =
                (first.parse().unwrap(), second.parse().unwrap());
            out
        })
        .fold(0, |acc, (lhs, rhs)| acc + lhs.overlap(rhs) as u16)
}

#[derive(Debug, Clone, Copy)]
struct SectionRange {
    start: u8,
    end: u8,
}

impl SectionRange {
    pub fn new(start: u8, end: u8) -> Self {
        SectionRange { start, end }
    }
    pub fn contains(self, other: SectionRange) -> bool {
        self.start <= other.start && self.end >= other.end
    }
    pub fn is_in(self, other: SectionRange) -> bool {
        self.start >= other.start && self.end <= other.end
    }
    pub fn contains_or_is_contained(self, other: SectionRange) -> bool {
        self.contains(other) || self.is_in(other)
    }
    pub fn overlap(self, other: SectionRange) -> bool {
        self.end >= other.start && self.start <= other.end
    }
}

impl FromStr for SectionRange {
    type Err = SectionParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (lhs, rhs) = s.split_once('-').ok_or(SectionParseError::NoMinusFound)?;
        let (lhs, rhs) = (
            lhs.parse()
                .map_err(|err| SectionParseError::ParseError(err))?,
            rhs.parse()
                .map_err(|err| SectionParseError::ParseError(err))?,
        );
        Ok(SectionRange::new(lhs, rhs))
    }
}

#[derive(Debug)]
pub enum SectionParseError {
    NoMinusFound,
    ParseError(ParseIntError),
}
