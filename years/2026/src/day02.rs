#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    const COUNT: u8 = 6;
    const COLORS: [(u8, Color); Self::COUNT as usize] = [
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

    #[inline(always)]
    const fn from_byte(b: u8) -> Self {
        const COLOR_FROM_NIBBLE: [Color; 8] = {
            let mut lut = [Color::Red; 8];
            let mut i = 0;
            while i < Color::COLORS.len() {
                let (letter, color) = Color::COLORS[i];
                lut[Color::key(letter) as usize] = color;
                i += 1;
            }
            let mut i = 0;
            while i < Color::COLORS.len() {
                let (letter, color) = Color::COLORS[i];
                assert!(lut[Color::key(letter) as usize] as u8 == color as u8);
                i += 1;
            }
            lut
        };
        COLOR_FROM_NIBBLE[Color::key(b) as usize]
    }

    fn distance(self, other: Self) -> u8 {
        if other > self {
            other as u8 - self as u8
        } else {
            Self::COUNT + other as u8 - self as u8
        }
    }
}

fn colors(input: &str) -> impl Iterator<Item = Color> {
    input.trim().bytes().map(Color::from_byte)
}

// Count "blocks" - a block is the run of 6 waypoints that repeats continuously.
// A pair of waypoints indicates a new run whenever the waypoint's rank - its position in the block
// - does not increase in that pair.
pub fn part_one(input: &str) -> Option<u64> {
    let mut prev = Color::Red;
    let mut block = 0;

    for color in colors(input) {
        if color <= prev {
            block += 1;
        }
        prev = color;
    }

    let distance = block * 6u64 + prev as u64;
    Some(distance)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut counts = [0u32; Color::COUNT as usize];
    colors(input).for_each(|color| {
        counts[color as usize] += 1;
    });

    let mut distance = 0;
    core::iter::once(0)
        .chain((1..Color::COUNT as usize).rev())
        .map(|color| (Color::COLORS[color].1, counts[color]))
        .filter(|&(_, count)| count != 0)
        .fold(Color::Red, |start, (end, count)| {
            distance += start.distance(end) as u32 + Color::COUNT as u32 * (count - 1);
            end
        });

    Some(distance.into())
}
