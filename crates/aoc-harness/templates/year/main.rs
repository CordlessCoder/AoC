#[cfg(feature = "dhat-heap")]
#[global_allocator]
static ALLOC: aoc_harness::dhat::Alloc = aoc_harness::dhat::Alloc;

fn main() -> std::process::ExitCode {
    aoc_harness::runner::main(&aoc_%YEAR%::DEFINITION)
}
