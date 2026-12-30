import heapq
from collections import Counter
from functools import partial, reduce
from itertools import cycle, product
from math import ceil, inf, prod, sqrt
from multiprocessing import Pool
from operator import add, gt, itemgetter, lt, sub
from pathlib import Path
from time import perf_counter


# Format string for solution output
FMT = "    Part {}: {} ★"


def solution_12(file_path):
    # Preparation

    # Reading input
    with open(file_path, "r") as file:
        rooms = [
            room.split("\n\n")[:3]
            for room in file
                .read()
                .translate({ord('"'): None, ord(":"): None})
                .removeprefix("Room ")
                .split("Room ")
        ]
    ROOMS = {
        name: {
            "recursive": tuple(recursive.splitlines()),
            "mundane": tuple(mundane.splitlines()),
        }
        for name, recursive, mundane in rooms
    }

    # Constants
    DIM = 19

    # Helper functions

    def get_mundane_graph(mundane):
        ns = {
            (r - 1, c - 1)
            for r, row in enumerate(mundane)
            for c, ch in enumerate(row) if ch == "."
        }
        graph, weights = {}, {}
        for n0 in ns:
            graph.setdefault(n0, set())
            r0, c0 = n0
            for dr, dc in (0, -1), (-1, 0), (0, 1), (1, 0):
                n1 = r0 + dr, c0 + dc
                if n1 in ns:
                    graph[n0].add(n1)
                    weights[n0, n1] = 1

        return graph, weights

    def djikstra(graph, weights, start):
        dists = {start: 0}
        if start not in graph:
            print(f"{start} not in graph")
            return dists
        heap, on_heap = [(0, start)], {start}
        heapq.heapify(heap)
        while heap:
            _, current = heapq.heappop(heap)
            on_heap.remove(current)
            for neighbor in graph[current]:
                dist = dists.get(current, inf) + weights[current, neighbor]
                if dist < dists.get(neighbor, inf):
                    dists[neighbor] = dist
                    if neighbor not in on_heap:
                        heapq.heappush(heap, (dist, neighbor))
                        on_heap.add(neighbor)

        return dists

    def distance(graph, weights, first=False):
        dim = (DIM - 1) // 2 if first else DIM
        OFFSET = 1 if first else 0
        START, MID, END = -1, dim - 1, 2 * dim - 1
        MAP = {START: -1, MID: 0, END: 1}

        def center(node):
            return MAP[node[0]], MAP[node[1]]

        dists = {}
        points = {n for n in graph if n[0] in (START, END) or n[1] in (START, END)}
        while points:
            ds = djikstra(graph, weights, (start := points.pop()))
            del ds[start]
            if not ds:
                continue
            for end in points:
                if end in ds:
                    p0, p1 = center(start), center(end)
                    dists[p0, p1] = dists[p1, p0] = ds[end] + OFFSET

        return dists

    # Part 1: only part on day 12
    cs = {}
    for name, maps in ROOMS.items():
        graph, weights = get_mundane_graph(maps["mundane"])
        cs[name] = distance(graph, weights, first=True)
    for n in range(9):
        cs_next = {}
        for name in ROOMS:
            graph, weights = {}, {}
            r = 0
            for row in ROOMS[name]["recursive"]:
                c = 0
                for name_rec in row:
                    for ((dr0, dc0), (dr1, dc1)), d in cs[name_rec].items():
                        p0, p1 = (r + dr0, c + dc0), (r + dr1, c + dc1)
                        graph.setdefault(p0, set()).add(p1)
                        weights[p0, p1] = d
                    c += 2
                r += 2
            cs_next[name] = distance(graph, weights)
        cs = cs_next

    solution_1 = cs["T"][(0, -1), (0, 1)] - 1
    print(FMT.format(1, solution_1))
    assert solution_1 == 951767742853854
    print(FMT.format(2, "No part 2, just a star"))


def solution_11(file_path):
    # Preparation
    with open(file_path, "r") as file:
        LINES = file.read().splitlines()

    # Part 1
    instructions = []
    for line in LINES:
        parts = line.split()[2:]
        match (len(parts), parts[1]):
            case (3, "+"): func = partial(add, int(parts[2])),
            case (3, "-"): func = partial(sub, int(parts[0])),
            case (7, "+"):
                c0, c1 = int(parts[2]), int(parts[-1])
                op = partial(add, c0)
                match parts[-2]:
                    case "<": func = op, partial(gt, c1)
                    case ">": func = op, partial(lt, c1)
            case (7, "-"):
                c0, c1 = int(parts[0]), int(parts[-1])
                op = partial(sub, c0)
                match parts[-2]:
                    case "<": func = op, partial(gt, c1)
                    case ">": func = op, partial(lt, c1)
        instructions.append(func)

    acc = 2026
    for instruction in instructions:
        if len(instruction) == 1 or instruction[1](acc):
            acc = instruction[0](acc)

    solution_1 = acc
    print(FMT.format(1, solution_1))
    assert solution_1 == 5227723

    # Part 2: interval mapping
    intervals = {(-inf, inf): 1}
    for line in LINES:
        parts = line.split()[2:]
        new_intervals = Counter()
        match (len(parts), parts[1]):
            case (3, "+"):
                c = int(parts[2])
                for (a, b), n in intervals.items():
                    new_intervals[a + c, b + c] += n
            case (3, "-"):
                c = int(parts[0])
                for (a, b), n in intervals.items():
                    new_intervals[c - b, c - a] += n
            case (7, "+"):
                c0, c1 = int(parts[2]), int(parts[-1])
                if parts[-2] == "<":
                    for (a, b), n in intervals.items():
                        if a < c1 < b:
                            new_intervals[a + c0, c1 + c0] += n
                            new_intervals[c1 - 1, b] += n
                        elif b <= c1:
                            new_intervals[a + c0, b + c0] += n
                        else:
                            new_intervals[a, b] += n
                else:
                    for (a, b), n in intervals.items():
                        if a < c1 < b:
                            new_intervals[a, c1 + 1] += n
                            new_intervals[c1 + c0, b + c0] += n
                        elif c1 <= a:
                            new_intervals[a + c0, b + c0] += n
                        else:
                            new_intervals[a, b] += n
            case (7, "-"):
                c0, c1 = int(parts[0]), int(parts[-1])
                if parts[-2] == "<":
                    for (a, b), n in intervals.items():
                        if a < c1 < b:
                            new_intervals[c0 - c1, c0 - a] += n
                            new_intervals[c1 - 1, b] += n
                        elif b <= c1:
                            new_intervals[c0 - b, c0 - a] += n
                        else:
                            new_intervals[a, b] += n
                else:
                    for (a, b), n in intervals.items():
                        if a < c1 < b:
                            new_intervals[a, c1 + 1] += n
                            new_intervals[c0 - b, c0 - c1] += n
                        elif c1 <= a:
                            new_intervals[c0 - b, c0 - a] += n
                        else:
                            new_intervals[a, b] += n
        intervals = new_intervals

    solution_2 = sum(n for (a, b), n in intervals.items() if a < 2026 < b)
    print(FMT.format(2, solution_2))
    assert solution_2 == 165854596323440


""" Day 10: structured differently due to multiprocessing """

# Constants
DRC = (0, -1), (-1, 0), (0, 1), (1, 0)


def solution_10_multi_distance(graphs, start, end, guess):
    """ Essentially A* with sum of maximal individual directional distances
    from shelter as heuristic """

    def neighbors(graphs, ps):
        for dr, dc in DRC:
            qs = tuple(
                q if (q := (r + dr, c + dc)) in graph[r, c] else (r, c)
                for (r, c), graph in zip(ps, graphs)
            )
            if qs != ps:
                yield qs

    ns = partial(neighbors, graphs)
    dists, heap, on_heap = {start: 0}, [(guess(start), start)], {start}
    heapq.heapify(heap)
    while heap:
        _, current = heapq.heappop(heap)
        if current == end:
            return dists[end]
        on_heap.remove(current)
        for neighbor in ns(current):
            dist = dists.get(current, inf) + 1
            if dist < dists.get(neighbor, inf):
                dists[neighbor] = dist
                if neighbor not in on_heap:
                    dist += guess(neighbor)
                    heapq.heappush(heap, (dist, neighbor))
                    on_heap.add(neighbor)


def solution_10_guess(shelter_dists, ps):
    return sum(
        max(sds[p, dir] for sds, p in zip(shelter_dists, ps))
        for dir in (1, 2, 3, 4)
    )


def solution_10(file_path):
    # Preparation
    with open(file_path, "r") as file:
        BLOCKS = file.read().split("\n\n")

    # Helper functions

    def distances(graph, start):
        """ Essentially Djikstra with keeping track of directional moves too """
        dists = dict.fromkeys(((start, n) for n in range(5)), 0)
        heap, on_heap = [(0, start)], {start}
        heapq.heapify(heap)
        while heap:
            _, current = heapq.heappop(heap)
            on_heap.remove(current)
            for neighbor in graph[current]:
                dist = dists.get((current, 0), inf) + 1
                if dist < dists.get((neighbor, 0), inf):
                    dists[neighbor, 0] = dist
                    for dir in 1, 2, 3, 4:
                        dists[neighbor, dir] = dists[current, dir]
                    match (neighbor[0] - current[0], neighbor[1] - current[1]):
                        case (-1,  0): dists[neighbor, 1] += 1
                        case ( 1,  0): dists[neighbor, 2] += 1
                        case ( 0, -1): dists[neighbor, 3] += 1
                        case ( 0,  1): dists[neighbor, 4] += 1
                    if neighbor not in on_heap:
                        heapq.heappush(heap, (dist, neighbor))
                        on_heap.add(neighbor)

        return dists

    # Build the regions
    regions = []
    for block in BLOCKS:
        block = block.splitlines()
        num_parts = block[1].count("@")
        len_part = (len(block[0]) - 1) // num_parts
        graphs = []
        for start in range(1, len(block[0]), len_part):
            tiles = set()
            for r, row in enumerate(block[1:-1]):
                for c, ch in enumerate(row[start:start+len_part]):
                    if ch != "#":
                        tiles.add((r, c))
            graph = {}
            for p in tiles:
                r, c = p
                for dr, dc in DRC:
                    q = r + dr, c + dc
                    if q in tiles:
                        graph.setdefault(p, set()).add(q)
            graphs.append(graph)
        regions.append(((len_part - 2, len_part - 2), tuple(graphs)))
    regions = tuple(regions)

    # Part 1: determine individual distances from shelter
    shelter_dists = tuple(
        tuple(distances(g, shelter) for g in gs)
        for shelter, gs in regions
    )
    solution_1 = prod(sum(ds[(0, 0), 0] for ds in sds) for sds in shelter_dists)
    print(FMT.format(1, solution_1))
    assert solution_1 == 63951003648

    # Part 2: dertermine mulit-distance
    with Pool(6) as pool:
        results = []
        for (shelter, gs), sds in zip(regions, shelter_dists):
            start = tuple((0, 0) for _ in range(len(gs)))
            end = tuple(shelter for _ in range(len(gs)))
            results.append(pool.apply_async(
                solution_10_multi_distance,
                (gs, start, end, partial(solution_10_guess, sds))
            ))
        solution_2 = prod(res.get() for res in results)
    print(FMT.format(2, solution_2))
    assert solution_2 == 1214024760


def solution_09(file_path):
    # Preparation

    # Constants
    TIMES = {"|": 2, "-": 3, "F": 5, "7": 7, "L": 11, "J": 13}
    UP, DOWN, LEFT, RIGHT = (-1, 0), (1, 0), (0, -1), (0, 1)

    # Helper functions

    def move(p0, p1):
        return p0[0] + p1[0], p0[1] + p1[1]

    def dist(p0, p1):
        return abs(p0[0] - p1[0]) + abs(p0[1] -p1[1])

    def timing(traces):
        return sum(
            TIMES[trace] * (1 + r + c * 1_000)
            for (r, c), trace in traces.items()
            if trace != "."
        )

    def to_nodes(position, trace):
        r, c = position[0] * 2, position[1] * 2
        match trace:
            case "|": return (r - 1, c), (r + 1, c)
            case "J": return (r - 1, c), (r, c - 1)
            case "L": return (r - 1, c), (r, c + 1)
            case "7": return (r + 1, c), (r, c - 1)
            case "F": return (r + 1, c), (r, c + 1)
            case "-": return (r, c - 1), (r, c + 1)

    def propose(traces, p):
        proposal = {"|", "J", "L", "7", "F", "-"}
        trace = traces.get(move(p, UP), "#")  # UP
        if trace in "JL-#":  # Block upwards => exclude IJL
            proposal.difference_update("|JL")
        elif trace != ".":  # => exclude 7F-
            proposal.difference_update("7F-")
        trace = traces.get(move(p, DOWN), "#")  # DOWN
        if trace in "7F-#": # Block downwards => exclude |7F
            proposal.difference_update("|7F")
        elif trace != ".":  # => exclude JL-
            proposal.difference_update("JL-")
        trace = traces.get(move(p, LEFT), "#")  # LEFT
        if trace in "|J7#": # Block to the left => exclude J7-
            proposal.difference_update("J7-")
        elif trace != ".":  # => exclude |FL
            proposal.difference_update("|FL")
        trace = traces.get(move(p, RIGHT), "#")  # RIGHT
        if trace in "|LF#": # Block to the right => exclude LF-
            proposal.difference_update("LF-")
        elif trace != ".":  # => exclude |J7
            proposal.difference_update("|J7")

        return tuple(proposal)

    def fill(traces, missing, connects):
        while True:
            removed = set()
            for p in missing:
                if len(proposal := propose(traces, p)) == 1:
                    trace = proposal[0]
                    traces[p] = trace
                    n1, n2 = to_nodes(p, trace)
                    connect(connects, n1, n2)
                    removed.add(p)
            if len(removed) == 0:
                break
            missing.difference_update(removed)

    def connect(connects, n1, n2):
        if n1 in connects and n2 in connects:
            # n0 <=> n1 <=> n2 <=> n3
            n0, n3 = connects[n1], connects[n2]
            del connects[n1]
            del connects[n2]
            connects[n0], connects[n3] = n3, n0
        elif n1 in connects:
            # n0 <=> n1 <=> n2
            n0 = connects[n1]
            del connects[n1]
            connects[n0], connects[n2] = n2, n0
        elif n2 in connects:
            # n1 <=> n2 <=> n3
            n3 = connects[n2]
            del connects[n2]
            connects[n1], connects[n3] = n3, n1
        else:
            connects[n1], connects[n2] = n2, n1

    def check(n1, n2):
        return (
            dist(n1, n2) == 2
            and (n1[0] != n2[0] or n1[1] % 2 == 1)
            and (n1[1] != n2[1] or n1[0] % 2 == 1)
        )

    # Reading input
    with open(file_path, "r") as file:
        MAINBOARD = file.read().splitlines()
    traces, missing, connects = {}, set(), {}
    for r, row in enumerate(MAINBOARD):
        for c, ch in enumerate(row):
            p = r, c
            match ch:
                case "#": continue
                case ".":
                    traces[p] = ch
                    missing.add(p)
                case trace:
                    traces[p] = ch
                    n1, n2 = to_nodes(p, trace)
                    connect(connects, n1, n2)

    # First mandatory filling of missing traces
    fill(traces, missing, connects)
    solution_1 = timing(traces)
    print(FMT.format(1, solution_1))
    assert solution_1 == 8091056495

    # Part 2 strategy: try to fit in pieces at the ends of the already
    # existing paths in the graph **without closing them** (that's an extra
    # condition). Then fill in madatory pieces. Repeat until all holes are
    # filled.
    while True:
        removed = set()
        for p in missing:
            take = []
            for trace in propose(traces, p):
                n1, n2 = to_nodes(p, trace)
                if (
                    n1 in connects and check(connects[n1], n2)
                    or n2 in connects and check(connects[n2], n1)
                ):
                    continue
                take.append((trace, n1, n2))
            if len(take) == 1:
                trace, n1, n2 = take[0]
                traces[p] = trace
                connect(connects, n1, n2)
                removed.add(p)
        if not removed:
            break
        missing.difference_update(removed)
        fill(traces, missing, connects)

    solution_2 = timing(traces)
    print(FMT.format(2, solution_2))
    assert solution_2 == 8792628563


def solution_08(file_path):
    # Preparation
    with open(file_path, "r") as file:
        line = next(file)
        SEED = line.split(": ")[1].strip()
        PWD_START = int(next(file).split(": ")[1])
        LEN = int(next(file).split(": ")[1])

    # Produce first 10_000 characters (mainly for 2. part)
    string = SEED
    start = 0
    while len(string) <= 10_000:
        string += string[start : 2 * start + 1][::-1]
        start += 1

    # Part 1: straight forward
    solution_1 = string[PWD_START - 1: PWD_START - 1 + LEN]
    print(FMT.format(1, solution_1))
    assert solution_1 == "qvbdtwnjwqjdtwqv"

    # Part 2: work back from endpoint
    START = len(SEED) - 1
    chars = []
    for d in range(LEN):
        i = 100_000_000_000_000 + PWD_START - 1 + d
        while i > 10_000:
            # Determine in which step the char at index i was added
            # => Solve: i <= START + n * (n + 1) / 2
            #        => 0 <= 2 * (START - i) + n + n * n
            #        => 0 <= [-1 + sqrt(b + 8 (i - START)] / 2
            n = ceil((-1 + sqrt(1 + 8 * (i - START))) / 2)
            i = START + n + ((n * (n + 1) // 2) - i - 1)  # Step back
        chars.append(string[i])
    solution_2 = "".join(chars)
    print(FMT.format(2, solution_2))
    assert solution_2 == "vbwtwnjvbdtqwnjv"


def solution_07(file_path):
    # Reading input
    with open(file_path, "r") as file:
        lines = file.read()

    # Build base for setting up system of linear equations based on instructions
    ATS, instructions, variables = {}, [], set()
    for line in lines.splitlines():
        point, _, *rest = line.split()
        if rest[0] == "at":
            ATS[point] = tuple(map(int, rest[-1].split(",")))
        elif rest[0] == "between":
            p1, p2 = rest[1], rest[3]
            instructions.append(("between", point, p1, p2))
            variables.update(instructions[-1][1:])
        elif rest[-2] == "from":
            p_from, (dx, dy) = rest[-1], map(int, rest[0].split(","))
            instructions.append(("from", point, p_from, dx, dy))
            variables.update(instructions[-1][1:3])
    INSTRUCTIONS = tuple(instructions)
    variables.difference_update(ATS)
    VARIABLES = tuple(sorted(ATS) + sorted(variables))
    POSITIONS = {var: 2 * i for i, var in enumerate(VARIABLES)}

    # Build augmented matrix A|b: system of linear equations from the instructions
    num_cols = 2 * len(VARIABLES) + 1  # 2 entries for x & y parts of variables and 1 for constant
    matrix = []
    for i, var in enumerate(VARIABLES):  # First the already set variables
        if i == len(ATS):
            break
        pos = ATS[var]
        i *= 2
        for di in 0, 1:  # One row for x- and one for y-component
            row = [0 for _ in range(num_cols)]
            row[i + di], row[-1] = 1, pos[di]
            matrix.append(row)
    for instruction in INSTRUCTIONS:  # Then equations from instructions
        switch, *rest = instruction
        match switch:
            case "between":  # p1 + p2 = 2 * p_between => p1 - 2 * p_between + p2 = 0
                p_between, p1, p2 = rest
                i_between, i1, i2 = POSITIONS[p_between], POSITIONS[p1], POSITIONS[p2]
                for di in 0, 1:  # One row for x- and one for y-component
                    row = [0 for _ in range(num_cols)]
                    row[i1 + di], row[i_between + di], row[i2 + di] = 1, -2, 1
                    matrix.append(row)
            case "from":  # p_to = p_from + (dx, dy) => p_to - p_from = (dx, dy)
                p_to, p_from, *dxy = rest
                i_to, i_from = POSITIONS[p_to], POSITIONS[p_from]
                for di in 0, 1:  # One row for x- and one for y-component
                    row = [0 for _ in range(num_cols)]
                    row[i_to + di], row[i_from + di], row[-1] = 1, -1, dxy[di]
                    matrix.append(row)

    # Gauss eleimination
    pr = 0
    for pc in range(2 * len(VARIABLES)):  # Pivot column
        for r in range(pr, len(matrix)):  # Find pivot row
            if (n := matrix[r][pc]) == 0:
                continue
            if r > pr:  # If pivot row comes after current pivot row index: swap rows
                buf = matrix[pr].copy()
                matrix[pr] = matrix[r]
                matrix[r] = buf
            if n != 1:  # If pivot item isn't 1 then normalize pivot row
                for j in range(pc, num_cols):
                    matrix[pr][j] /= n
            for r in range(len(matrix)):  # Eliminate item in pivot column
                if r == pr:
                    continue
                if (n := matrix[r][pc]) != 0:
                    for j in range(pc, num_cols):
                        matrix[r][j] -= n * matrix[pr][j]
            pr += 1
            break
        if pr == len(matrix):
            break

    # Solving equations as far as possible
    solved = {
        j: n
        for i, var in enumerate(VARIABLES[:len(ATS)])
        for j, n in zip((2 * i, 2 * i + 1), ATS[var])
    }
    while True:
        num_solved = len(solved)
        for r in range(2 * len(ATS), len(matrix)):
            count = 0
            for c in range(r, num_cols - 1):
                if matrix[r][c] != 0 and c not in solved:
                    count += 1
                    if count == 1:
                        c_first = c
                    elif count == 2:
                        break
            if count == 1:
                lhs = sum(
                    matrix[r][c] * solved[c]
                    for c in range(r, num_cols - 1)
                    if c != c_first and c in solved
                )
                solved[c_first] = (matrix[r][-1] - lhs) / matrix[r][c_first]
        if num_solved == len(solved):
            break

    # Fetch solution for SHOVEL and X (lets hope they exist)
    i_shovel, i_X = POSITIONS["SHOVEL"], POSITIONS["X"]
    solution_1 = f"{solved[i_shovel]:.0f},{solved[i_shovel + 1]:.0f}"
    print(FMT.format(1, solution_1))
    assert solution_1 == "19811,18879"
    solution_2 = f"{solved[i_X]:.0f},{solved[i_X + 1]:.0f}"
    print(FMT.format(2, solution_2))
    assert solution_2 == "16335,17193"


def solution_06(file_path):
    # Preparation

    # Reading input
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

    # Helper functions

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

    print(FMT.format(1, solution_1))
    assert solution_1 == 1282
    print(FMT.format(2, solution_2))
    assert solution_2 == "42,37"


def solution_05(file_path):
    # Preparation

    # Helper functions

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

    # Reading input
    with open(file_path, "r") as file:
        BUTTONS = tuple(file.read().strip().split())
    FUNCS = tuple(map(to_func, BUTTONS))

    # Part 1
    solution_1 = sum({
        reduce(apply, combo, 0)
        for r in range(1, 4)
        for combo in product(FUNCS, repeat=r)
    })
    print(FMT.format(1, solution_1))
    assert solution_1 == 25836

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
    solution_2 = sum_numbers
    print(FMT.format(2, solution_2))
    assert solution_2 == 38417765


def solution_04(file_path):
    # Preparation

    # Reading input
    with open(file_path, "r") as file:
        BARCODES = tuple(file.read().splitlines())

    # Helper function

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
    solution_1 = sum(len(find(code)) for code in BARCODES)
    print(FMT.format(1, solution_1))
    assert solution_1 == 8144

    # Part 2
    solution_2 = len(find("".join(BARCODES)))
    print(FMT.format(2, solution_2))
    assert solution_2 == 1932


def solution_03(file_path):
    # Preparation
    with open(file_path, "r") as file:
        lines = file.read().splitlines()
    ROWS, COLS = len(lines), len(lines[0])
    MAP = [list(line) for line in lines]

    # Part 1
    solution_1 = sum(
        MAP[r1 := r0 + drc][c0] == "#"
            and line[c1 := c0 + drc] == "#"
            and MAP[r1][c1] == "#"
        for r0, line in enumerate(MAP)
        for c0, ch in enumerate(line)
        if ch == "#"
        for drc in range(1, min(ROWS - r0, COLS - c0))
    )
    print(FMT.format(1, solution_1))
    assert solution_1 == 306

    # Part 2
    solution_2 = sum(
        MAP[r1 := r0 + dr][c1 := c0 + dc] == "#"
            and MAP[r1 + dc][c1 - dr] == "#"
            and MAP[r0 + dc][c0 - dr] == "#"
        for r0, line in enumerate(MAP)
        for c0, ch in enumerate(line)
        if ch == "#"
        for dr in range(min(ROWS - r0, c0 + 1))
        for dc in range(1, min(COLS - c0, ROWS - r0 - dr))
    )
    print(FMT.format(2, solution_2))
    assert solution_2 == 1254


def solution_02(file_path):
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
    solution_1 = steps
    print(FMT.format(1, solution_1))
    assert solution_1 == 3937

    # Part 2
    counts, colors = Counter(PROGRAM), list(COLORS)
    steps, dist = 0, 6
    for c in reversed(colors):
        if (count := counts.get(c, 0)) > 0:
            steps += dist + (count - 1) * 6
            dist = 6
        dist -= 1
    solution_2 = steps
    print(FMT.format(2, solution_2))
    assert solution_2 == 6397


def solution_01(file_path):
    # Preparation
    key, get = itemgetter(1), itemgetter(0)
    with open(file_path, "r") as file:
        lines = (line.rstrip() for line in file)
        NUMBERS = tuple(map(get, sorted(Counter(lines).items(), key=key)))

    # Part 1
    solution_1 = prod(map(int, NUMBERS[-3:]))
    print(FMT.format(1, solution_1))
    assert solution_1 == 82169685

    # Part 2
    solution_2 = prod(map(int, NUMBERS[:3]))
    print(FMT.format(2, solution_2))
    assert solution_2 == 201179790


DAYS = (
    (1, "Dusty Shed", solution_01),
    (2, "Fulminating Farmland", solution_02),
    (3, "Foggy Forest", solution_03),
    (4, "Perilous Pier", solution_04),
    (5, "Rhythmic Factory", solution_05),
    (6, "Obscured Airfield", solution_06),
    (7, "Lava Flows", solution_07),
    (8, "Word Pass", solution_08),
    (9, "Peaceful Parlor", solution_09),
    (10, "Icy Expanse", solution_10),
    (11, "Sprawling Warehouse", solution_11),
    (12, "Unfathomable Workshop", solution_12),
)


if __name__ == "__main__":
    outer_start = perf_counter()
    print("ADVENT OF CODE 2026 ...")
    for day, part, solution in DAYS:
        print(f"--- Day {day}: {part} ---")
        start = perf_counter()
        solution(Path(f"input/day_{day:02}.txt"))
        end = perf_counter()
        ms = int((end - start) * 1_000)
        print(f"    [Timing: {ms} ms]")
    outer_end = perf_counter()
    ms = int((outer_end - outer_start) * 1_000)
    print(f"[Timing total: {ms} ms]");
