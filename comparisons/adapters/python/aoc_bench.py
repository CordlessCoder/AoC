"""Batch protocol for solver-mode adapters written in Python, as described in
crates/aoc-harness/src/adapter.rs."""

import os
import sys
import time
import zlib


def run(solve):
    """Reads stdin as bytes and either prints `solve`'s answer once or runs the batch protocol."""
    data = sys.stdin.buffer.read()
    answer = str(solve(data)).encode()
    out = sys.stdout.buffer
    if os.environ.get("AOC_BENCH") != "1":
        out.write(answer + b"\n")
        return

    warmup_ns = int(os.environ.get("AOC_BENCH_WARMUP_MS", "500")) * 1_000_000
    sample_ns = int(os.environ.get("AOC_BENCH_SAMPLE_MS", "10")) * 1_000_000
    samples = int(os.environ.get("AOC_BENCH_SAMPLES", "50"))

    def batch(count):
        start = time.perf_counter_ns()
        for _ in range(count):
            solve(data)
        return time.perf_counter_ns() - start

    out.write(b"aoc-bench 1\n")
    out.write(f"input {len(data)} {zlib.crc32(data):08x}\n".encode())
    out.write(f"answer {len(answer)}\n".encode() + answer + b"\n")

    solves, elapsed, size = 0, 0, 1
    while elapsed < warmup_ns or solves == 0:
        elapsed += batch(size)
        solves += size
        size *= 2
    out.write(f"warmup {solves} {elapsed}\n".encode())

    size = max(1, -(-sample_ns * solves // elapsed))
    out.write(f"batch {size}\n".encode())
    for _ in range(samples):
        out.write(f"sample {size} {batch(size)}\n".encode())
    out.write(b"end\n")
