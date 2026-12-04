use crate::Color;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Generation(usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum ColorInstruction {
    Color(Color),
    Any {
        narrowed_generation: Generation,
        narrowed_color: Color,
    },
}

impl ColorInstruction {
    fn can_match(&mut self, generation: Generation, color: Color) -> bool {
        match self {
            &mut ColorInstruction::Color(previous) => previous == color,
            ColorInstruction::Any {
                narrowed_generation,
                narrowed_color,
            } if *narrowed_generation == generation && *narrowed_color != color => {
                return false;
            }
            ColorInstruction::Any {
                narrowed_generation,
                narrowed_color,
            } => {
                *narrowed_generation = generation;
                *narrowed_color = color;
                true
            }
        }
    }
}

#[derive(Default)]
struct Scratch {
    candidate: Vec<ColorInstruction>,
}

impl Scratch {
    fn solve(&mut self, mut barcode: impl Iterator<Item = u8> + Clone) -> u64 {
        let candidate = &mut self.candidate;
        candidate.clear();
        'candidates: while let Some(color) = barcode.next() {
            let instruction = match Color::from_byte(color) {
                Some(color) => ColorInstruction::Color(color),
                None => ColorInstruction::Any {
                    narrowed_generation: Generation(usize::MAX),
                    narrowed_color: Color::Red,
                },
            };
            candidate.push(instruction);
            let rest = barcode.clone();
            for (idx, restriction) in rest.enumerate() {
                let Some(color) = Color::from_byte(restriction) else {
                    continue;
                };
                let len = candidate.len();
                if !candidate[idx % len].can_match(Generation(len), color) {
                    continue 'candidates;
                }
            }
            break;
        }
        candidate.len() as u64
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut total = 0;
    let mut scratch = Scratch::default();
    for line in input.lines() {
        total += scratch.solve(line.bytes());
    }
    Some(total)
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(Scratch::default().solve(input.bytes().filter(|&b| b != b'\n')))
}
