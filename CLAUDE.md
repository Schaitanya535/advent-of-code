# CLAUDE.md

Advent of Code solutions, organised by year and day, with shared Python helpers in `python_utils/`.

## Running

Python is managed with uv (`pyproject.toml`, Python 3.13). `python_utils/` is installed into the venv as a package, so no `PYTHONPATH` is needed.

```bash
uv sync                                   # first time only
uv run 2025/day_01.py      # run from the repo root
```

Input paths inside the solutions are relative to the repo root, so always run from there.

## Layout

```
2025/
├── day_XX.py
└── inputs/           # gitignored: AoC asks not to publish inputs
    ├── day_XX.txt        # puzzle input
    └── day_XX_test.txt   # example input
python_utils/
├── file_reader.py   # input parsers: read_lines, read_raw, read_ints, read_grid, read_blocks, read_columns, read_range_input, ...
└── directions.py    # grid neighbour offsets (DIRECTIONS_8, ...)
```

## Adding a day

1. Create `YYYY/day_XX.py` and import parsers from `python_utils.file_reader`.
2. Put inputs in `YYYY/inputs/` and reference them as `"YYYY/inputs/day_XX.txt"`.
3. Check the solution on `day_XX_test.txt` before running it on the real input.
