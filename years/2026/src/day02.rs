use crate::Color;
use fearless_simd::{Level, Simd, SimdBase, SimdFrom, SimdInt, SimdMask, dispatch, u8x16};

fn colors(input: &[u8]) -> impl DoubleEndedIterator<Item = Color> {
    input
        .trim_ascii()
        .iter()
        .copied()
        .map(Color::from_byte_infallible)
}

// `Level::baseline()` is the level this build enables at compile time (AVX2 under the workspace's
// x86-64-v3 pin). `Level::new()` would detect at runtime and pick AVX-512 natively but AVX2 under
// valgrind, so benchmarks would measure a different path.
pub fn part_one(input: &str) -> Option<u64> {
    dispatch!(Level::baseline(), simd => part_one_simd(simd, input))
}

fn key_simd<S: Simd>(bytes: S::u8s) -> S::u8s {
    (bytes >> 2) & 0b111
}

// Count "blocks" - a block is the run of 6 waypoints that repeats continuously.
// A pair of waypoints indicates a new run whenever the waypoint's rank - its position in the block
// - does not increase in that pair.
pub fn part_one_simd<S: Simd>(simd: S, input: &str) -> Option<u64> {
    const RANK_REFERENCE_VECTOR: [u8; 16] = {
        let mut lut = [0; _];
        let mut i = 0;
        while i < lut.len() {
            let color = match Color::COLOR_FROM_NIBBLE[i % Color::COLOR_FROM_NIBBLE.len()] {
                Some(color) => color,
                _ => Color::Red,
            };
            lut[i] = color as u8;
            i += 1;
        }
        lut
    };
    let input = input.trim_ascii();

    let mut block = 0;
    // Use signed SIMD as x86 has no unsigned greater than
    let rank_lut = S::i8s::block_splat(u8x16::simd_from(simd, RANK_REFERENCE_VECTOR).cast_signed());

    let mut remaining = input.as_bytes();
    while remaining.len() > S::u8s::LEN {
        let chunk = key_simd::<S>(S::u8s::from_slice(simd, &remaining[..S::u8s::LEN]));
        let next_neighbors =
            key_simd::<S>(S::u8s::from_slice(simd, &remaining[1..][..S::u8s::LEN]));
        let ranked_chunk = rank_lut.swizzle_dyn_within_blocks(chunk);
        let ranked_next_neighbors = rank_lut.swizzle_dyn_within_blocks(next_neighbors);

        let non_increasing_mask = !ranked_next_neighbors.simd_gt(ranked_chunk);
        let non_increasing = non_increasing_mask.to_bitmask().count_ones();

        remaining = &remaining[S::u8s::LEN..];
        block += non_increasing;
    }

    if let Some(Color::Red) = colors(input.as_bytes()).next() {
        block += 1;
    }

    let mut remaining_waypoints = colors(remaining);
    let mut prev = remaining_waypoints.next().unwrap_or(Color::Red);
    for color in remaining_waypoints {
        if color <= prev {
            block += 1;
        }
        prev = color;
    }

    let distance = block * 6 + prev as u32;
    Some(distance.into())
}

pub fn part_two(input: &str) -> Option<u64> {
    let waypoints = input.as_bytes().trim_ascii();
    let last_rank = b"oygbvr"
        .iter()
        .position(|color| waypoints.contains(color))?
        + 1;
    Some(6 * (waypoints.len() - 1) as u64 + last_rank as u64)
}
