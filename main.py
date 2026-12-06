from collections import Counter
from functools import reduce
from itertools import cycle, product
from math import prod, sqrt
from operator import itemgetter
from pathlib import Path


def day_06(file_path):
    # Preparation

    def delta(level, step, i):
        if i < step:
            return (level, level + i)
        if i < 2 * step:
            return (level + i % step, level + step)
        if i < 3 * step:
            return (level + step, level + step - i % step)
        return (level + step - i % step, level)

    def rotate_90_degree(coordinates, step):
        return coordinates[1], step - coordinates[0]

    with open(file_path, "r") as file:
        lines = file.read().splitlines()
    GRAPH = {}
    for line in lines:
        light, connects = line.split("-")
        light, connects = int(light), list(map(int, connects.split(",")))
        base = GRAPH.setdefault(light, set())
        base.update(connects)
        for connect in connects:
            GRAPH.setdefault(connect, set()).add(light)
    COORDINATES = {1: (47, 30), 2: (29, 59), 3: (56, 35)}
    SPECIAL = 2026

    # Part 1 & 2
    coordinates, level, lights = {}, 0, set(GRAPH)
    while True:  # Peel layers of, from the outside in
        # Build next layer and identify corners
        corners, layer = [], set()
        for light in lights:
            connects = GRAPH[light]
            count = sum(1 for light in connects if light in lights)
            if count > 3:
                continue
            if count == 2:  # Corner light
                corners.append(light)
            layer.add(light)
        lights.difference_update(layer)  # Remove layer from all lights

        # Pick normalizing start
        step = len(layer) // 4
        if level == 0:  # Random choice for first pass
            last = corners[0]
            if last == SPECIAL or last in COORDINATES:
                coordinates[last] = level, level
            layer.discard(last)
            i = 1
        else:  # Pick the first 2 lights that align with the last layer
            for corner in corners:  # Start with corner that aligns
                if corner in GRAPH[last_1]:
                    if corner == SPECIAL or corner in COORDINATES:
                        coordinates[corner] = level, level
                    layer.discard(corner)
                    break
            for light in GRAPH[last_2]:  # Follow with light that alingns
                if light in layer:
                    last = light
                    last_1 = last
                    if last == SPECIAL or last in COORDINATES:
                        coordinates[last] = level, level + 1
                    layer.discard(last)
                    break
            i = 2
        # Go into layer as deep as needed (usually only 1 step)
        check = SPECIAL in layer or not layer.isdisjoint(COORDINATES)
        stop = False
        while layer:
            for light in GRAPH[last]:
                if light not in layer:
                    continue
                if i == 1:
                    last_1 = light
                elif i == 2:
                    last_2 = light
                    if not check:
                        stop = True
                        break
                if light == SPECIAL or light in COORDINATES:
                    coordinates[light] = delta(level, step, i)
                layer.discard(light)
                last = light
                i += 1
                break
            if stop:
                break
        # Break out of while loop when only the center light remains (part 1)
        if len(lights) == 1:
            solution_1 = lights.pop()
            if solution_1 == SPECIAL or solution_1 in COORDINATES:
                coordinates[solution_1] = level + 1, level + 1
            break
        level += 1

    # Rotate and flip until it fits
    step = int(sqrt(len(GRAPH))) - 1
    X, Y = COORDINATES[1]
    for n in range(8):
        if n == 4:  # Flip in 5th pass
            for c in 1, 2, 3, SPECIAL:
                x, y = coordinates[c]
                coordinates[c] = step - x, y
        elif n > 0:  # Rotate if not first or 5th pass
            for c in 1, 2, 3, SPECIAL:
                coordinates[c] = rotate_90_degree(coordinates[c], step)
        # Get shift from first coordinate
        x, y = coordinates[1]
        dx, dy = X - x, Y - y
        for c in 2, 3:  # Shift 2 and 3 and check if it fits
            x, y = coordinates[c]
            if (x + dx, y + dy) != COORDINATES[c]:
                break
        else:  # It fits: shift special coordinate
            x, y = coordinates[SPECIAL]
            solution_2 = f"{x + dx},{y + dy}"
            break

    print(f" 1.) {solution_1}")
    assert solution_1 == 1282
    print(f" 2.) {solution_2}")
    assert solution_2 == "42,37"


def day_05(file_path):
    # Preparation
    def to_func(button):
        button = button[1:-1]
        if button == "bksp":
            return lambda m: m // 10
        if button == "oct":
            return lambda m: int(oct(m)[2:])
        if button.startswith("*"):
            return lambda m: m * int(button[1:])
        if button.startswith("/"):
            return lambda m: m // int(button[1:])
        if (i := button.find("->")) >= 0:
            return lambda m: int(str(m).replace(button[:i], button[i+2:]))
        return lambda m: m * 10 + int(button)

    def apply(n, func):
        return func(n)

    with open(file_path, "r") as file:
        BUTTONS = tuple(file.read().strip().split())
    FUNCS = tuple(map(to_func, BUTTONS))

    # Part 1
    sum_numbers = sum({
        reduce(apply, combo, 0)
        for r in range(1, 4)
        for combo in product(FUNCS, repeat=r)
    })
    print(f" 1.) {sum_numbers}")
    assert sum_numbers == 25836

    # Part 2
    sum_numbers, numbers, last_numbers = 0, set(), [0]
    while last_numbers:
        next_numbers = []
        for n in last_numbers:
            for func in FUNCS:
                if (m := func(n)) < 10_000 and m not in numbers:
                    numbers.add(m)
                    next_numbers.append(m)
                    sum_numbers += m
        last_numbers = next_numbers
    print(f" 2.) {sum_numbers}")
    assert sum_numbers == 38417765


def day_04(file_path):
    # Preparation
    with open(file_path, "r") as file:
        BARCODES = tuple(file.read().splitlines())

    def find(code):
        for i in range(1, len(code)):
            pattern = list(code[:i])
            stop = False
            for j in range(i, len(code), i):
                for k, c in enumerate(code[j:j+i]):
                    if c != "?" and pattern[k] != c:
                        if pattern[k] == "?":
                            pattern[k] = c
                        else:
                            stop = True
                            break
                if stop:
                    break
            else:
                return pattern
        return code

    # Part 1
    solution = sum(len(find(code)) for code in BARCODES)
    print(f" 1.) {solution}")
    assert solution == 8144

    # Part 2
    solution = len(find("".join(BARCODES)))
    print(f" 2.) {solution}")
    assert solution == 1932


def day_03(file_path):
    # Preparation
    with open(file_path, "r") as file:
        lines = file.read().splitlines()
    ROWS, COLS = len(lines), len(lines[0])
    MAP = [list(line) for line in lines]

    # Part 1
    num_squares = sum(
        MAP[r1 := r0 + drc][c0] == "#"
            and MAP[r0][c1 := c0 + drc] == "#"
            and MAP[r1][c1] == "#"
        for r0, line in enumerate(MAP)
        for c0, ch in enumerate(line)
        if ch == "#"
        for drc in range(1, min(ROWS - r0, COLS - c0))
    )
    print(f" 1.) {num_squares}")
    assert num_squares == 306

    # Part 2
    num_squares = sum(
        MAP[r1 := r0 + dr][c1 := c0 + dc] == "#"
            and MAP[r1 + dc][c1 - dr] == "#"
            and MAP[r0 + dc][c0 - dr] == "#"
        for r0, line in enumerate(MAP)
        for c0, ch in enumerate(line)
        if ch == "#"
        for dr in range(0, min(ROWS - r0, c0 + 1))
        for dc in range(1, min(COLS - c0, ROWS - r0 - dr))
    )
    print(f" 2.) {num_squares}")
    assert num_squares == 1254


def day_02(file_path):
    # Preparation
    with open(file_path, "r") as file:
        PROGRAM = file.read()
    COLORS = "roygbv"

    # Part 1
    colors = cycle(COLORS)
    next(colors)
    steps = 0
    for s in PROGRAM:
        for c in colors:
            steps += 1
            if s == c:
                break
    print(f" 1.) {steps}")
    assert steps == 3937

    # Part 2
    counts, colors = Counter(PROGRAM), list(COLORS)
    steps, dist = 0, 6
    for c in reversed(colors):
        if (count := counts.get(c, 0)) > 0:
            steps += dist + (count - 1) * 6
            dist = 6
        dist -= 1
    print(f" 2.) {steps}")
    assert steps == 6397


def day_01(file_path):
    # Preparation
    key, get = itemgetter(1), itemgetter(0)
    with open(file_path, "r") as file:
        lines = (line.rstrip() for line in file)
        NUMBERS = tuple(map(get, sorted(Counter(lines).items(), key=key)))

    # Part 1
    solution = prod(map(int, NUMBERS[-3:]))
    print(f" 1.) {solution}")
    assert solution == 82169685

    # Part 2
    solution = prod(map(int, NUMBERS[:3]))
    print(f" 2.) {solution}")
    assert solution == 201179790


DAYS = day_01, day_02, day_03, day_04, day_05, day_06


if __name__ == "__main__":
    for day, func in enumerate(DAYS, start=1):
        print(f"Day {day}:")
        func(Path(f"input/day_{day:02}.txt"))
