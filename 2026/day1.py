from functools import reduce
from python_utils.file_reader import read_ints


def get_freq(ids: list[int]) -> list[tuple[int, int]]:
    frequency: dict[int, int] = {}
    for id in ids:
        if id in frequency:
            frequency[id] = frequency[id] + 1
        else:
            frequency[id] = 1
    inverse_freq = [(y, x) for (x, y) in frequency.items()]
    inverse_freq.sort(reverse=True)
    return inverse_freq


def get_top_n_by_frequncy(ids: list[int], n: int) -> list[int]:

    inverse_freq = get_freq(ids)
    return [y for (_, y) in inverse_freq[:n]]


def get_bottom_n_by_frequncy(ids: list[int], n: int) -> list[int]:

    inverse_freq = get_freq(ids)
    return [y for (_, y) in inverse_freq[-n:]]


def get_prod(ids: list[int]) -> int:
    return reduce(lambda x, y: x * y, ids)


def main():
    # Test input first
    test_lines = read_ints("2026/inputs/day_01_test.txt")
    top_test_ids = get_top_n_by_frequncy(test_lines, 3)
    print(top_test_ids)
    print(get_prod(top_test_ids))

    bottom_test_ids = get_bottom_n_by_frequncy(test_lines, 3)

    print("bottom ids test", bottom_test_ids)
    print("bottom ids product", get_prod(bottom_test_ids))

    print()

    # Actual input
    lines = read_ints("2026/inputs/day_01.txt")

    top_ids = get_top_n_by_frequncy(lines, 3)
    print(top_ids)
    print(get_prod(top_ids))
    bottom_ids = get_bottom_n_by_frequncy(lines, 3)
    print("bottom ids", bottom_ids)
    print("bottom ids product", get_prod(bottom_ids))


if __name__ == "__main__":
    main()
