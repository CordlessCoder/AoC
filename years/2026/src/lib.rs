//! Advent of Code 2026.

pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    pub const COUNT: u8 = 6;
    pub const COLORS: [(u8, Color); Self::COUNT as usize] = [
        (b'r', Color::Red),
        (b'o', Color::Orange),
        (b'y', Color::Yellow),
        (b'g', Color::Green),
        (b'b', Color::Blue),
        (b'v', Color::Violet),
    ];
    const fn key(byte: u8) -> u8 {
        (byte >> 2) & 0b111
    }

    pub const COLOR_FROM_NIBBLE: [Option<Color>; 8] = {
        let mut lut = [None; 8];
        let mut i = 0;
        while i < Color::COLORS.len() {
            let (letter, color) = Color::COLORS[i];
            lut[Color::key(letter) as usize] = Some(color);
            i += 1;
        }
        let mut i = 0;
        while i < Color::COLORS.len() {
            let (letter, color) = Color::COLORS[i];
            assert!(lut[Color::key(letter) as usize].unwrap() as u8 == color as u8);
            i += 1;
        }
        lut
    };

    #[inline(always)]
    pub const fn from_byte(b: u8) -> Option<Self> {
        Self::COLOR_FROM_NIBBLE[Color::key(b) as usize]
    }

    #[inline(always)]
    pub const fn from_byte_infallible(b: u8) -> Self {
        const LUT_INFALLIBLE: [Color; 8] = {
            let mut lut = [Color::Red; _];
            let mut i = 0;
            while i < lut.len() {
                if let Some(color) = Color::COLOR_FROM_NIBBLE[i % Color::COLOR_FROM_NIBBLE.len()] {
                    lut[i] = color;
                };
                i += 1;
            }
            lut
        };
        LUT_INFALLIBLE[Color::key(b) as usize]
    }
}

/// Every day here is solved by `cargo solve` and `cargo all`. The bracketed cases are the ones
/// `cargo time` and the benchmark targets measure; see `aoc_harness::registry`.
#[macro_export]
macro_rules! registry {
    ($then:path) => {
        $then! {
            krate: $crate,
            year: 2026,
            days: [
                1 => day01 [
                    part1(1) = part_one,
                    part2(2) = part_two,
                ],
                2 => day02 [
                    part1(1) = part_one,
                    part2(2) = part_two,
                ],
                3 => day03 [
                    part1(1) = part_one,
                    part2(2) = part_two,
                ],
                4 => day04 [
                    part1(1) = part_one,
                    part2(2) = part_two,
                ],
            ],
        }
    };
}

registry!(aoc_harness::define_year);
