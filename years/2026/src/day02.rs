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
    const COLORS: [Color; Self::COUNT as usize] = [
        Color::Red,
        Color::Orange,
        Color::Yellow,
        Color::Green,
        Color::Blue,
        Color::Violet,
    ];

    fn distance(self, other: Self) -> u8 {
        if self == other {
            Self::COUNT
        } else {
            (Self::COUNT + other as u8 - self as u8) % Self::COUNT
        }
    }
}

fn colors(input: &str) -> impl Iterator<Item = Color> {
    use Color::*;
    input.trim().bytes().map(|b| match b {
        b'r' => Red,
        b'o' => Orange,
        b'y' => Yellow,
        b'g' => Green,
        b'b' => Blue,
        b'v' => Violet,
        _ => unreachable!(),
    })
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut steps = 0;
    colors(input).fold(Color::Red, |start, end| {
        steps += start.distance(end) as u32;
        end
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
        .map(|color| (Color::COLORS[color], counts[color]))
        .filter(|&(_, count)| count != 0)
        .fold(Color::Red, |start, (end, count)| {
            distance += start.distance(end) as u32 + Color::COUNT as u32 * (count - 1);
            end
        });

    Some(distance.into())
}
