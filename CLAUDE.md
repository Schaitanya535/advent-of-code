# CLAUDE.md

Advent of Code solutions, organised by year and day. 2025 is Python (shared helpers in `python_utils/`); 2026 is Rust, a member of the Cargo workspace at the root.

## Running

Python is managed with uv (`pyproject.toml`, Python 3.13). `python_utils/` is installed into the venv as a package, so no `PYTHONPATH` is needed.

```bash
uv sync                   # first time only
uv run 2025/day_01.py     # run from the repo root
```

Input paths inside the Python solutions are relative to the repo root, so always run from there.

Rust years are crates in the root Cargo workspace; each day is a binary in `src/bin/`. Day files pass repo-root-relative paths (`"2026/inputs/day_01.txt"`, same as Python); `rust_utils::read_files` resolves them against the repo root, so these work from any directory:

```bash
cargo run -p aoc2026 --bin day_01     # real input: 2026/inputs/day_01.txt
cargo test -p aoc2026 --bin day_01    # example input: 2026/inputs/day_01_test.txt
```

## Layout

```
2025/
├── day_XX.py
└── inputs/           # gitignored: AoC asks not to publish inputs
    ├── day_XX.txt        # puzzle input
    └── day_XX_test.txt   # example input
2026/
├── Cargo.toml        # package aoc2026
├── APPROACH.md       # how to approach a day: types, parse, signatures, logic
├── src/bin/day_XX.rs
└── inputs/           # gitignored
rust_utils/           # shared Rust helpers (lib crate, workspace member; aoc2026 depends on it)
dsa/                  # Rust DSA pattern reference (lib crate, one tested module per topic): cargo test -p dsa
lld/                  # Rust LLD designs (lib crate, one tested design per file; approach in lld/GUIDE.md): cargo test -p lld
python_utils/
├── file_reader.py   # input parsers: read_lines, read_raw, read_ints, read_grid, read_blocks, read_columns, read_range_input, ...
└── directions.py    # grid neighbour offsets (DIRECTIONS_8, ...)
```

## Adding a day (Python)

1. Create `YYYY/day_XX.py` and import parsers from `python_utils.file_reader`.
2. Put inputs in `YYYY/inputs/` and reference them as `"YYYY/inputs/day_XX.txt"`.
3. Check the solution on `day_XX_test.txt` before running it on the real input.

## Adding a day (Rust)

Copy `2026/src/bin/day_01.rs` to `day_XX.rs`, change the input file names, and drop the inputs into `2026/inputs/`. For a new year, add a crate `YYYY/` (package `aocYYYY`) and list it in the root `Cargo.toml` `members`.
