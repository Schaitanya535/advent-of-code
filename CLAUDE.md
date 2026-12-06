# CLAUDE.md

Advent of Code solutions, organised by year and day, with shared Python helpers in `utils/`.

## Running

Python is managed with uv (`pyproject.toml`, Python 3.13). `utils/` is installed into the venv as a package, so no `PYTHONPATH` is needed.

```bash
uv sync                                   # first time only
uv run advent_of_code/2025/day_01.py      # run from the repo root
```

Input paths inside the solutions are relative to the repo root, so always run from there.

## Layout

```
advent_of_code/
└── 2025/
    ├── day_XX.py
    └── inputs/
        ├── day_XX.txt        # puzzle input
        └── day_XX_test.txt   # example input
utils/
├── file_reader.py   # input parsers: read_lines, read_raw, read_ints, read_grid, read_blocks, read_columns, read_range_input, ...
└── directions.py    # grid neighbour offsets (DIRECTIONS_8, ...)
```

## Adding a day

1. Create `advent_of_code/YYYY/day_XX.py` and import parsers from `utils.file_reader`.
2. Put inputs in `advent_of_code/YYYY/inputs/` and reference them as `"advent_of_code/YYYY/inputs/day_XX.txt"`.
3. Check the solution on `day_XX_test.txt` before running it on the real input.
