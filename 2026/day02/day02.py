from pathlib import Path

WAYPOINTS = "roygbvroygbv"
INPUT_PATH = Path(__file__).resolve().parent / "input.txt"


def main() -> None:
    with INPUT_PATH.open() as fin:
        lines = [line.strip() for line in fin]

    program = lines[0]

    sol1 = solve_part1(program)
    print(f"p1: {sol1}")

    sol2 = solve_part2(program)
    print(f"p2: {sol2}")


def solve_part1(program: str) -> int:
    position = 0
    for instruction in program:
        offset = position % (len(WAYPOINTS) // 2) + 1
        add = WAYPOINTS[offset:].find(instruction)

        position += add + 1

    return position


def solve_part2(program: str) -> int:
    # We start on a red waypoint; this is the reverse order of the waypoints,
    # meaning the farthest one is now the first one we can find here.
    FAR = "vbgyo"

    # The theoretical maximum is D = 6n -- for 18 instructions, that is 18 * 6 = 108.
    # We will subtract our initial deficit from that theoretical maxium.
    # We find the first instruction that gives us some initial deficit (down to 0) and record that.
    initial_deficit = 5
    for c in FAR:
        if c in program:
            break

        initial_deficit -= 1

    return len(program) * 6 - initial_deficit


if __name__ == "__main__":
    main()
