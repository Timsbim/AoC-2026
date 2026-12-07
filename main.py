from collections import Counter
from functools import reduce
from itertools import cycle, product
from math import prod, sqrt
from operator import itemgetter
from pathlib import Path


def day_07(file_path):
    # Preparation
    with open(file_path, "r") as file:
        instructions = file.read()
    ATS, INSTRUCTIONS = {}, []
    for line in instructions.splitlines():
        point, _, *rest = line.split()
        if rest[0] == "at":
            ATS[point] = tuple(map(int, rest[-1].split(",")))
        elif rest[0] == "between":
            INSTRUCTIONS.append(("between", point, rest[1], rest[3]))
        elif rest[-2] == "from":
            p_from, (dx, dy) = rest[-1], map(int, rest[0].split(","))
            INSTRUCTIONS.append(("from", point, p_from, dx, dy))
        else:
            print("Ups!")

    # Part 1
    ats = dict(ATS)
    instructions = list(INSTRUCTIONS)
    while "SHOVEL" not in ats:
        new_instructions = []
        for instr in INSTRUCTIONS:
            switch, *rest = instr
            match switch:
                case "between":
                    p_between, p1, p2 = rest
                    if p1 in ats and p2 in ats:
                        (x1, y1), (x2, y2) = ats[p1], ats[p2]
                        ats[p_between] = (x1 + x2) // 2, (y1 + y2) // 2
                    elif p_between in ats and p1 in ats:
                        (x1, y1), (x2, y2) = ats[p1], ats[p_between]
                        ats[p2] = x2 + (x2 - x1), y2 + (y2 - y1)
                    elif p_between in ats and p2 in ats:
                        (x1, y1), (x2, y2) = ats[p_between], ats[p2]
                        ats[p1] = x1 - (x2 - x1), y1 - (y2 - y1)
                    else:
                        new_instructions.append(instr)
                case "from":
                    p_to, p_from, dx, dy = rest
                    if p_from in ats:
                        x, y = ats[p_from]
                        ats[p_to] = x + dx, y + dy
                    elif p_to in ats:
                        x, y = ats[p_to]
                        ats[p_from] = x - dx, y - dy
                    else:
                        new_instructions.append(instr)
                case _:
                    print("Ups!")
        instructions = new_instructions

    solution = str(ats["SHOVEL"])[1:-1].replace(" ", "")
    print(f" 1.) {solution}")
    assert solution == "19811,18879"

    # Part 2 (with SymPy)
    variables = set(ATS)
    instructions = list(INSTRUCTIONS)
    for instr in instructions:
        switch, *rest = instr
        match switch:
            case "between":
                variables.update(rest)
            case "from":
                variables.update(rest[:2])
            case _:
                print("Ups!")

    from sympy import symbols, Matrix
    from sympy.solvers.solveset import linsolve

    variables = {var: n for n, var in enumerate(sorted(variables))}
    syms = [symbols(f"{var}_{sub}") for var in variables for sub in ("x", "y")]
    equations = []
    for instr in instructions:
        switch, *rest = instr
        match switch:
            case "between":
                p_between, p1, p2 = rest
                if p_between in variables and p1 in variables and p2 in variables:
                    i_inbetween = 2 * variables[p_between]
                    i1, i2 = 2 * variables[p1], 2 * variables[p2]
                    equations.append(2 * syms[i_inbetween] - syms[i1] - syms[i2])
                    equations.append(2 * syms[i_inbetween + 1] - syms[i1 + 1] - syms[i2 + 1])
            case "from":
                p_to, p_from, dx, dy = rest
                if p_to in variables and p_from in variables:
                    i_to, i_from = 2 * variables[p_to], 2 * variables[p_from]
                    equations.append(syms[i_to] - syms[i_from] - dx)
                    equations.append(syms[i_to + 1] - syms[i_from + 1] - dy)
            case _:
                print("Ups!")
    for p in ATS:
        i = 2 * variables[p]
        x, y = ATS[p]
        equations.append(syms[i] - x)
        equations.append(syms[i + 1] - y)

    solutions = linsolve(equations, syms).args[0]
    solution = f"{solutions[-2]},{solutions[-1]}"
    print(f" 2.) {solution}")
    assert solution == "16335,17193"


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

    def update_targets(targets, light, level, step, i):
        if light == SPECIAL or light in TARGETS:
            targets[light] = delta(level, step, i)

    def rotate_90_degree(targets, step):
        return targets[1], step - targets[0]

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
    TARGETS = {1: (47, 30), 2: (29, 59), 3: (56, 35)}
    SPECIAL = 2026

    # Part 1 & 2
    targets, lights, level = {}, set(GRAPH), 0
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
        if len(targets) < 4:
            # Pick normalizing start
            step = len(layer) // 4
            if level == 0:  # Random choice for first pass
                last = corners[0]
                update_targets(targets, last, level, step, 0)
                layer.discard(last)
                i = 1
            else:  # Pick the first 2 lights that align with the last layer
                for corner in corners:  # Start with corner that aligns
                    if corner in GRAPH[last_1]:
                        update_targets(targets, corner, level, step, 0)
                        layer.discard(corner)
                        break
                for light in GRAPH[last_2]:  # Follow with light that alingns
                    if light in layer:
                        last = last_1 = light
                        update_targets(targets, light, level, step, 1)
                        layer.discard(last)
                        break
                i = 2
            # Go into layer as deep as needed (usually only 1 step)
            check = SPECIAL in layer or not layer.isdisjoint(TARGETS)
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
                    update_targets(targets, light, level, step, i)
                    layer.discard(light)
                    last = light
                    i += 1
                    break
                if stop:
                    break
        # Break out of while loop when only the center light remains (part 1)
        if len(lights) == 1:
            solution_1 = lights.pop()
            update_targets(targets, solution_1, level + 1, step, 0)
            break
        level += 1

    # Rotate and flip until it fits
    step = int(sqrt(len(GRAPH))) - 1
    X, Y = TARGETS[1]
    for n in range(8):
        if n == 4:  # Flip in 5th pass
            for c in 1, 2, 3, SPECIAL:
                x, y = targets[c]
                targets[c] = step - x, y
        elif n > 0:  # Rotate if not first or 5th pass
            for c in 1, 2, 3, SPECIAL:
                targets[c] = rotate_90_degree(targets[c], step)
        # Get shift from first coordinate
        x, y = targets[1]
        dx, dy = X - x, Y - y
        for c in 2, 3:  # Shift 2 and 3 and check if it fits
            x, y = targets[c]
            if (x + dx, y + dy) != TARGETS[c]:
                break
        else:  # It fits: shift special coordinate
            x, y = targets[SPECIAL]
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


DAYS = day_01, day_02, day_03, day_04, day_05, day_06, day_07


if __name__ == "__main__":
    for day, func in enumerate(DAYS, start=1):
        print(f"Day {day}:")
        func(Path(f"input/day_{day:02}.txt"))
