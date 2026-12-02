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

    fn distance(self, other: Self) -> u8 {
        if other > self {
            other as u8 - self as u8
        } else {
            Self::COUNT + other as u8 - self as u8
        }
    }
}

fn colors(input: &str) -> impl Iterator<Item = Color> {
    const COLOR_FROM_NIBBLE: [Color; 16] = {
        let mut lut = [Color::Red; 16];
        let mut i = 0;
        while i < Color::COLORS.len() {
            let (letter, color) = Color::COLORS[i];
            lut[(letter & 0xF) as usize] = color;
            i += 1;
        }
        lut
    };
    input
        .trim()
        .bytes()
        .map(|b| COLOR_FROM_NIBBLE[(b & 0xF) as usize])
}

pub fn part_one(input: &str) -> Option<u64> {
    let (steps, _) = colors(input).fold((0, Color::Red), |(mut steps, start), end| {
        steps += start.distance(end) as u32;
        (steps, end)
    });
    Some(steps.into())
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
