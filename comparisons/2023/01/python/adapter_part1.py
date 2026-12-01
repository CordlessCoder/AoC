"""Solver adapter for d1p1.py."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "adapters" / "python"))

import aoc_bench  # noqa: E402
from d1p1 import solve  # noqa: E402

aoc_bench.run(solve)
