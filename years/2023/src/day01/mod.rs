//! 2023 day 1, from AoCopt.

mod iterative;
#[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
mod manual_simd;
mod naive;
mod onepass;
#[cfg(feature = "nightly")]
mod stdsimd;
mod with_regex;

pub fn part_one(input: &str) -> Option<u32> {
    Some(naive::solution(input))
}

pub fn part_two(_input: &str) -> Option<u32> {
    None
}

pub fn part_one_onepass(input: &str) -> Option<u32> {
    Some(onepass::solution(input))
}

/// Hand-written AVX2. The workspace builds for x86-64-v3, which has it.
pub fn part_one_manual_simd(input: &str) -> Option<u32> {
    #[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
    return Some(manual_simd::solution(input));
    #[cfg(not(all(target_arch = "x86_64", target_feature = "avx2")))]
    panic!("the manual_simd variant needs x86_64 with AVX2 enabled at compile time");
}

#[cfg(feature = "nightly")]
pub fn part_one_stdsimd(input: &str) -> Option<u32> {
    Some(stdsimd::solution(input))
}

pub fn part_one_regex(input: &str) -> Option<u32> {
    Some(with_regex::solve(input))
}

pub fn part_one_iterative(input: &str) -> Option<u64> {
    Some(iterative::solution(input))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        crate::check_example(1, 1, part_one);
    }

    #[test]
    fn test_part_one_onepass() {
        crate::check_example(1, 1, part_one_onepass);
    }

    #[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
    #[test]
    fn test_part_one_manual_simd() {
        crate::check_example(1, 1, part_one_manual_simd);
    }

    #[cfg(feature = "nightly")]
    #[test]
    fn test_part_one_stdsimd() {
        crate::check_example(1, 1, part_one_stdsimd);
    }

    #[test]
    fn test_part_one_regex() {
        crate::check_example(1, 1, part_one_regex);
    }

    #[test]
    fn test_part_one_iterative() {
        crate::check_example(1, 1, part_one_iterative);
    }
}
