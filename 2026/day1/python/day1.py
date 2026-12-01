from math import prod


def _parse_and_sort(lines: list[str]) -> list[tuple[int, int]]:
    records = {}
    for line in lines:
        id = int(line)
        records[id] = records.get(id, 0) + 1
    return sorted(records.items(), key=lambda item: item[1], reverse=True)


def solve_part1(entries: list[tuple[int, int]]) -> int:
    return prod(key for key, _ in entries[:3])


def solve_part2(entries: list[tuple[int, int]]) -> int:
    return prod(key for key, _ in entries[-3:])


def main():
    with open("../input.txt", "rt") as fin:
        lines = [line.strip() for line in fin]

    parsed = _parse_and_sort(lines)

    sol1 = solve_part1(parsed)
    print(sol1)

    sol2 = solve_part2(parsed)
    print(sol2)


if __name__ == "__main__":
    main()
