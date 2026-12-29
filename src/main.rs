use std::collections::{BinaryHeap, HashMap, HashSet};
use std::fmt::Write;
use std::fs::File;
use std::io::Read;
use std::iter::{chain, successors, zip};
use std::thread::spawn;
use std::time::Instant;

const DAYS: [(usize, &str, for<'a> fn(&'a str)); 12] = [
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
];

macro_rules! solution {
    ($part:literal, $solution:expr) => {
        println!("    Part {}: {} ★", $part, $solution);
    };
}

fn main() {
    let start = Instant::now();
    println!("ADVENT OF CODE 2026 ...");

    // Preparation: set up buffers
    let mut file_path = String::with_capacity(16);
    let mut input = String::with_capacity(2_usize.pow(16));

    // Go over the days
    for (day, part, solution) in DAYS.into_iter() {
        file_path.clear();
        let _ = write!(file_path, "input/day_{:<02}.txt", day);
        let Ok(mut file) = File::open(&file_path) else {
            println!("Day {day}: no input file available!");
            continue;
        };
        input.clear();
        if file.read_to_string(&mut input).is_err() {
            println!("Day {day}: couldn't read file");
            continue;
        }
        println!("--- Day {day}: {part} ---");
        let start = Instant::now();
        solution(&input);
        let ms = start.elapsed().as_millis();
        println!("    Timing: {ms} ms");
    }
    let ms = start.elapsed().as_millis();
    println!("... Timing total: {ms} ms");
}

fn solution_12(input: &str) {
    // Preparation
    const DIM: usize = 19;
    type T = usize;
    const INF: T = T::MAX;
    type Node = (T, T);
    type Nodes = HashSet<Node>;
    type Edge = (Node, Node);
    type Graph = HashMap<Node, Nodes>;
    type Weights = HashMap<Edge, usize>;
    type Distances = HashMap<Node, usize>;
    type Heap = BinaryHeap<(usize, Node)>;
    type Layer = HashMap<char, Weights>;

    #[derive(Debug)]
    struct Room<'a> {
        name: char,
        map: &'a str,
        graph: Graph,
        weights: Weights,
    }
    type Rooms<'a> = Vec<Room<'a>>;

    // Helper functions

    fn djikstra(graph: &Graph, weights: &Weights, start: Node) -> Distances {
        let mut dists = Distances::from([(start, 0)]);
        if !graph.contains_key(&start) {
            return dists;
        }
        let mut heap = Heap::from([(0, start)]);
        let mut on_heap = Nodes::from([start]);
        while let Some((_, current)) = heap.pop() {
            on_heap.remove(&current);
            for neighbor in &graph[&current] {
                let dist = dists
                    .get(&current)
                    .map(|dist| dist.saturating_add(weights[&(current, *neighbor)]))
                    .unwrap_or(INF);
                if &dist < dists.get(neighbor).unwrap_or(&INF) {
                    dists.insert(*neighbor, dist);
                    if !on_heap.contains(neighbor) {
                        heap.push((INF - dist, *neighbor));
                        on_heap.insert(*neighbor);
                    }
                }
            }
        }

        dists
    }

    fn distances(graph: &Graph, weights: &Weights, first: bool) -> Weights {
        let (dim, offset) = if first { (DIM / 2, 1) } else { (DIM, 0) };
        let (start, mid, end) = (0, dim, 2 * dim);

        let map = |n: T| -> T {
            if n == start {
                0
            } else if n == mid {
                1
            } else {
                2
            }
        };
        let center = |node: Node| -> Node { (map(node.0), map(node.1)) };

        let mut rim: Vec<_> = graph
            .keys()
            .filter(|node| node.0 == start || node.0 == end || node.1 == start || node.1 == end)
            .copied()
            .collect();
        let mut next_weights = Weights::new();
        while let Some(start) = rim.pop() {
            let mut dists = djikstra(graph, weights, start);
            dists.remove(&start);
            if !dists.is_empty() {
                for end in &rim {
                    if let Some(dist) = dists.get(end) {
                        let (p0, p1) = (center(start), center(*end));
                        next_weights.insert((p0, p1), dist + offset);
                        next_weights.insert((p1, p0), dist + offset);
                    }
                }
            }
        }
        next_weights
    }

    // Process the input into `Rooms`
    let rooms: Rooms = input
        .split("\n\n\n")
        .map(|room| {
            let (name, rest) = room.trim_prefix("Room \"").split_once("\n\n").unwrap();
            let name = name.chars().next().unwrap();
            let (map, mundane) = rest.split_once("\n\n").unwrap();
            let mundane: Vec<_> = mundane.lines().map(|line| line.as_bytes()).collect();
            let (graph, weights) = mundane
                .iter()
                .enumerate()
                .flat_map(|(r, line)| {
                    line.iter()
                        .copied()
                        .enumerate()
                        .filter(|(_, b)| b == &b'.')
                        .map(move |(c, _)| (r, c))
                })
                .fold(
                    (Graph::new(), Weights::new()),
                    |(mut graph, mut weights), (r0, c0)| {
                        chain(
                            (r0.saturating_sub(1)..(r0 + 2).min(mundane[0].len()))
                                .filter(|r| r != &r0)
                                .map(move |r| (r, c0)),
                            (c0.saturating_sub(1)..(c0 + 2).min(mundane.len()))
                                .filter(|c| c != &c0)
                                .map(move |c| (r0, c)),
                        )
                        .filter(|(r, c)| mundane[*r][*c] == b'.')
                        .for_each(|node| {
                            graph.entry((r0, c0)).or_insert(Nodes::new()).insert(node);
                            weights.insert(((r0, c0), node), 1);
                        });
                        (graph, weights)
                    },
                );
            Room {
                name,
                map,
                graph,
                weights,
            }
        })
        .collect();

    // Recurse 9 times throgh layers of expanded rooms
    let base_layer: Layer = rooms
        .iter()
        .map(|room| (room.name, distances(&room.graph, &room.weights, true)))
        .collect();
    let layer = successors(Some(base_layer), |layer| {
        let handles: Vec<_> = rooms
            .iter()
            .map(|room| {
                let mut r = 0;
                let (graph, weights) = room.map.lines().fold(
                    (Graph::new(), Weights::new()),
                    |(mut graph, mut weights), line| {
                        let mut c = 0;
                        for name in line.chars() {
                            for (edge, dist) in layer[&name].iter() {
                                let ((dr0, dc0), (dr1, dc1)) = *edge;
                                let (p0, p1) = ((r + dr0, c + dc0), (r + dr1, c + dc1));
                                graph.entry(p0).or_insert(Nodes::new()).insert(p1);
                                weights.insert((p0, p1), *dist);
                            }
                            c += 2;
                        }
                        r += 2;
                        (graph, weights)
                    },
                );
                let handle = spawn(move || distances(&graph, &weights, false));
                (room.name, handle)
            })
            .collect();
        let layer: Layer = handles
            .into_iter()
            .map(|(name, handle)| (name, handle.join().unwrap()))
            .collect();
        Some(layer)
    })
    .nth(9)
    .unwrap();

    let solution_1 = layer[&'T'][&((1, 0), (1, 2))] - 1;
    //solution!(1, solution_1);
    solution!(1, solution_1);
    assert_eq!(solution_1, 951767742853854);
    solution!(2, "No part 2, just a star");
}

fn solution_11(input: &str) {
    // Part 1
    let mut buf: Vec<&str> = Vec::with_capacity(7);
    let solution_1 = input.lines().fold(2026, |acc, line| {
        buf.clear();
        buf.extend(line.split_whitespace().skip(2));
        match (buf.len(), buf[1]) {
            (3, "+") => buf[2].parse::<isize>().unwrap() + acc,
            (3, "-") => buf[0].parse::<isize>().unwrap() - acc,
            (7, op) => match (op, buf[5], acc < buf[6].parse::<isize>().unwrap()) {
                (_, "<", false) => acc,
                (_, ">", true) => acc,
                ("+", _, _) => buf[2].parse::<isize>().unwrap() + acc,
                ("-", _, _) => buf[0].parse::<isize>().unwrap() - acc,
                _ => unreachable!(),
            },
            _ => unreachable!(),
        }
    });
    solution!(1, solution_1);
    assert_eq!(solution_1, 5227723);

    // Part 2: interval mapping
    type T = isize;
    const NINF: T = T::MIN;
    const PINF: T = T::MAX;
    type Interval = (T, T);
    type Counts = HashMap<Interval, usize>;

    fn add(n: T, c: T) -> T {
        match (n, c) {
            (NINF, _) => NINF,
            (PINF, _) => PINF,
            _ => n + c,
        }
    }

    fn sub(c: T, n: T) -> T {
        match (c, n) {
            (_, NINF) => PINF,
            (_, PINF) => NINF,
            _ => c - n,
        }
    }

    fn update_counts(
        mut counts: Counts,
        count: (Interval, usize),
        cs: (T, T),
        switch: (&str, &str),
    ) -> Counts {
        let (((a, b), n), (c0, c1)) = (count, cs);
        match switch {
            ("+", "<") => {
                if a < c1 && c1 < b {
                    *counts.entry((add(a, c0), c1 + c0)).or_insert(0) += n;
                    *counts.entry((c1 - 1, b)).or_insert(0) += n;
                } else if b <= c1 {
                    *counts.entry((add(a, c0), add(b, c0))).or_insert(0) += n;
                } else {
                    *counts.entry((a, b)).or_insert(0) += n;
                }
            }
            ("+", ">") => {
                if a < c1 && c1 < b {
                    *counts.entry((a, c1 + 1)).or_insert(0) += n;
                    *counts.entry((c1 + c0, add(b, c0))).or_insert(0) += n;
                } else if c1 <= a {
                    *counts.entry((add(a, c0), add(b, c0))).or_insert(0) += n;
                } else {
                    *counts.entry((a, b)).or_insert(0) += n;
                }
            }
            ("-", "<") => {
                if a < c1 && c1 < b {
                    *counts.entry((c0 - c1, sub(c0, a))).or_insert(0) += n;
                    *counts.entry((c1 - 1, b)).or_insert(0) += n;
                } else if b <= c1 {
                    *counts.entry((sub(c0, b), sub(c0, a))).or_insert(0) += n;
                } else {
                    *counts.entry((a, b)).or_insert(0) += n;
                }
            }
            ("-", ">") => {
                if a < c1 && c1 < b {
                    *counts.entry((a, c1 + 1)).or_insert(0) += n;
                    *counts.entry((sub(c0, b), c0 - c1)).or_insert(0) += n;
                } else if c1 <= a {
                    *counts.entry((sub(c0, b), sub(c0, a))).or_insert(0) += n;
                } else {
                    *counts.entry((a, b)).or_insert(0) += n;
                }
            }
            _ => unreachable!(),
        }
        counts
    }

    let solution_2 = input
        .lines()
        .fold(Counts::from([((NINF, PINF), 1)]), |counts, line| {
            buf.clear();
            buf.extend(line.split_whitespace().skip(2));
            match (buf.len(), buf[1]) {
                (3, op) => {
                    let c0 = match op {
                        "+" => buf[2].parse::<T>().unwrap(),
                        "-" => buf[0].parse::<T>().unwrap(),
                        _ => unreachable!(),
                    };
                    counts.into_iter().fold(
                        HashMap::<Interval, usize>::new(),
                        |mut counts, ((a, b), n)| {
                            let int = match op {
                                "+" => (add(a, c0), add(b, c0)),
                                "-" => (sub(c0, b), sub(c0, a)),
                                _ => unreachable!(),
                            };
                            *counts.entry(int).or_insert(0) += n;
                            counts
                        },
                    )
                }
                (7, op) => {
                    let cs = match op {
                        "+" => (buf[2].parse::<T>().unwrap(), buf[6].parse::<T>().unwrap()),
                        "-" => (buf[0].parse::<T>().unwrap(), buf[6].parse::<T>().unwrap()),
                        _ => unreachable!(),
                    };
                    let switch = (op, buf[5]);
                    counts.into_iter().fold(Counts::new(), |counts, count| {
                        update_counts(counts, count, cs, switch)
                    })
                }
                _ => unreachable!(),
            }
        })
        .into_iter()
        .filter(|((a, b), _)| a < &2026 && &2026 < b)
        .map(|(_, n)| n)
        .sum::<usize>();
    solution!(2, solution_2);
    assert_eq!(solution_2, 165854596323440);
}

fn solution_10(input: &str) {
    // For later: in part 2 use a u128 instead of [Node; 12]. I've done that
    // already, but it produced a solution for the 2. region that was 1 off (28
    // instead of 27). All other solutions were spot on. 😵‍💫

    // Preparation

    // Types and constants
    type T = usize;
    const INF: T = T::MAX;
    type Node = (T, T);
    type Nodes = HashSet<Node>;
    type Graph = HashMap<Node, Nodes>;
    type Distances = HashMap<(Node, T), T>;
    // For part 2
    type MultiNode = [Node; 12];
    type MultiNodes = HashSet<MultiNode>;
    type MultiDistances = HashMap<MultiNode, T>;

    // Helper functions

    fn distances(graph: &Graph, start: Node) -> Distances {
        // Essentially Djikstra
        let mut dists = Distances::from_iter((0..5).map(move |n| ((start, n), 0)));
        let mut heap = BinaryHeap::from([(INF, start)]);
        let mut on_heap = Nodes::from([start]);

        while let Some((_, current)) = heap.pop() {
            on_heap.remove(&current);
            let dist = dists.get(&(current, 0)).map(|&d| d + 1).unwrap_or(INF);
            graph[&current].iter().for_each(|&neighbor| {
                if dist < *dists.get(&(neighbor, 0)).unwrap_or(&INF) {
                    let dir = match (neighbor.0 + 1 - current.0, neighbor.1 + 1 - current.1) {
                        (0, 1) => 1,
                        (2, 1) => 2,
                        (1, 0) => 3,
                        (1, 2) => 4,
                        _ => unreachable!(),
                    };
                    for n in 0..5 {
                        let dist = if n == 0 {
                            dist
                        } else if n == dir {
                            dists[&(current, n)] + 1
                        } else {
                            dists[&(current, n)]
                        };
                        dists.insert((neighbor, n), dist);
                    }

                    if !on_heap.contains(&neighbor) {
                        heap.push((INF - dist, neighbor));
                        on_heap.insert(neighbor);
                    }
                }
            });
        }

        dists
    }

    fn set_neighbors(graphs: &[Graph], mnode: MultiNode, neighbors: &mut Vec<MultiNode>) {
        // Get all neighbors in the multi-graph
        let (mut up, mut down, mut left, mut right) = (mnode, mnode, mnode, mnode);
        for (i, graph) in graphs.iter().enumerate() {
            let node = mnode[i];
            let (r, c) = node;
            let nodes = &graph[&node];
            // Step up if possible
            if r > 0 && nodes.contains(&(r - 1, c)) {
                up[i].0 -= 1;
            }
            // Step down if possible
            if nodes.contains(&(r + 1, c)) {
                down[i].0 += 1;
            }
            // Step left if possible
            if c > 0 && nodes.contains(&(r, c - 1)) {
                left[i].1 -= 1;
            }
            // Step right if possible
            if nodes.contains(&(r, c + 1)) {
                right[i].1 += 1;
            }
        }
        let ns = [up, down, left, right]
            .into_iter()
            .filter(|mn| mn != &mnode);
        neighbors.extend(ns);
    }

    fn guess(distss: &[Distances], mnode: MultiNode) -> T {
        // Guess the distance from the multi-node to the multi-shelter: maximum
        // over indiviual distances. Used for the heuristic in the A* algorithm.
        (1..5)
            .map(|dir| {
                zip(distss.iter(), mnode.iter().copied())
                    .map(move |(dists, node)| dists[&(node, dir)])
                    .max()
                    .unwrap()
            })
            .sum()
    }

    fn multi_distances(
        graphs: &[Graph],
        distss: &[Distances],
        start: MultiNode,
        end: MultiNode,
    ) -> T {
        // Essentially A* with sum of maximal individual directional distances
        // from shelter as heuristic
        let mut dists = MultiDistances::from([(start, 0)]);
        let mut heap = BinaryHeap::from([(0, start)]);
        let mut on_heap = MultiNodes::from([start]);
        let mut neighbors: Vec<MultiNode> = Vec::with_capacity(4);

        while let Some((_, current)) = heap.pop() {
            on_heap.remove(&current);
            if current == end {
                return dists[&end];
            }
            let dist = dists.get(&current).map(|&d| d + 1).unwrap_or(INF);
            set_neighbors(graphs, current, &mut neighbors);
            neighbors.drain(..).for_each(|neighbor| {
                if dist < *dists.get(&neighbor).unwrap_or(&INF) {
                    dists.insert(neighbor, dist);
                    if !on_heap.contains(&neighbor) {
                        let priority = INF - dist - guess(distss, neighbor);
                        heap.push((priority, neighbor));
                        on_heap.insert(neighbor);
                    }
                }
            });
        }

        INF
    }

    // Read input: build the regions: shelter point and graphs for the parts
    let regions: Vec<_> = input
        .split("\n\n")
        .map(|block| {
            let block: Vec<_> = block.lines().skip(1).map(|row| row.as_bytes()).collect();
            let num_parts = block[0].iter().filter(|b| b == &&b'@').count();
            let len_part = (block[0].len() - 1) / num_parts;
            let graphs = (1..block[0].len())
                .step_by(len_part)
                .map(|start| {
                    block
                        .iter()
                        .enumerate()
                        .flat_map(|(r, row)| {
                            row[start..start + len_part]
                                .iter()
                                .enumerate()
                                .filter(|(_, b)| b != &&b'#')
                                .map(move |(c, _)| (r, start + c))
                        })
                        .fold(Graph::new(), |mut graph, (r0, c0)| {
                            let c0_normalized = c0 - start;
                            let neighbors: Nodes = chain(
                                (r0.saturating_sub(1)..r0 + 2)
                                    .filter(|&r| r != r0 && block[r][c0] != b'#')
                                    .map(move |r| (r, c0_normalized)),
                                (c0.saturating_sub(1).max(start)..c0 + 2)
                                    .filter(|&c| c != c0 && block[r0][c] != b'#')
                                    .map(move |c| (r0, c - start)),
                            )
                            .collect();
                            graph.insert((r0, c0_normalized), neighbors);
                            graph
                        })
                })
                .collect::<Vec<_>>();
            ((len_part - 2, len_part - 2), graphs)
        })
        .collect();

    // Collect all the individual distances from the shelters (stored because
    // they are needed in part 2)
    let distss: Vec<_> = regions
        .iter()
        .map(|(shelter, graphs)| {
            graphs
                .iter()
                .map(move |graph| distances(graph, *shelter))
                .collect::<Vec<_>>()
        })
        .collect();

    // Part 1: individual distances added up per region and then multiplied
    let solution_1 = distss
        .iter()
        .map(|ds| ds.iter().map(|d| d[&((0, 0), 0)]).sum::<T>())
        .product::<T>();
    solution!(1, solution_1);
    assert_eq!(solution_1, 63951003648);

    // Part 2: now with multinodes
    let handles: Vec<_> = zip(regions.into_iter(), distss.into_iter())
        .map(|((shelter, graphs), dists)| {
            let (start, mut end) = ([(0, 0); 12], [(0, 0); 12]);
            (0..graphs.len()).for_each(|i| {
                end[i] = shelter;
            });
            spawn(move || multi_distances(&graphs, &dists, start, end))
        })
        .collect();
    let solution_2 = handles
        .into_iter()
        .map(|handle| handle.join().unwrap())
        .product::<T>();
    solution!(2, solution_2);
    assert_eq!(solution_2, 1214024760)
}

fn solution_09(input: &str) {
    // Preparation
    type T = usize;
    type Trace = u8;
    type Position = (T, T);
    type Positions = HashSet<Position>;
    type Connections = HashMap<Position, Position>;
    type Proposals = Vec<Trace>;
    type Traces = HashMap<Position, Trace>;

    enum Direction {
        Up,
        Down,
        Left,
        Right,
    }

    // Helper functions

    fn shift(position: &Position, direction: Direction) -> Position {
        use Direction::*;
        match direction {
            Up => (position.0 - 1, position.1),
            Down => (position.0 + 1, position.1),
            Left => (position.0, position.1 - 1),
            Right => (position.0, position.1 + 1),
        }
    }

    fn dist(position_0: &Position, position_1: &Position) -> usize {
        position_0.0.abs_diff(position_1.0) + position_0.1.abs_diff(position_1.1)
    }

    fn timing(traces: &Traces) -> usize {
        traces
            .iter()
            .filter(|(_, trace)| trace != &&b'.')
            .map(|(position, trace)| {
                let score = match trace {
                    b'|' => 2,
                    b'-' => 3,
                    b'F' => 5,
                    b'7' => 7,
                    b'L' => 11,
                    b'J' => 13,
                    _ => unreachable!(),
                };
                score * (1 + (position.0 - 1) + (position.1 - 1) * 1_000)
            })
            .sum()
    }

    fn to_positions(position: &Position, trace: Trace) -> (Position, Position) {
        let (r, c) = (position.0 * 2, position.1 * 2);
        match trace {
            b'|' => ((r - 1, c), (r + 1, c)),
            b'J' => ((r - 1, c), (r, c - 1)),
            b'L' => ((r - 1, c), (r, c + 1)),
            b'7' => ((r + 1, c), (r, c - 1)),
            b'F' => ((r + 1, c), (r, c + 1)),
            b'-' => ((r, c - 1), (r, c + 1)),
            _ => unreachable!(),
        }
    }

    fn propose(traces: &Traces, position: &Position, proposals: &mut Proposals) {
        use Direction::*;

        proposals.clear();

        let mut take = [true; 6];
        let mut trace = traces.get(&shift(position, Up)).unwrap_or(&b'#');
        if b"JL-#".contains(trace) {
            // Block upwards => exclude IJL
            take[0] = false;
            take[1] = false;
            take[2] = false;
        } else if trace != &b'.' {
            // => exclude 7F-
            take[3] = false;
            take[4] = false;
            take[5] = false;
        }
        trace = traces.get(&shift(position, Down)).unwrap_or(&b'#');
        if b"7F-#".contains(trace) {
            // Block downwards => exclude |7F
            take[0] = false;
            take[3] = false;
            take[4] = false;
        } else if trace != &b'.' {
            // => exclude JL-
            take[1] = false;
            take[2] = false;
            take[5] = false;
        }
        trace = traces.get(&shift(position, Left)).unwrap_or(&b'#');
        if b"|J7#".contains(trace) {
            // Block to the left => exclude J7-
            take[1] = false;
            take[3] = false;
            take[5] = false;
        } else if trace != &b'.' {
            // => exclude |FL
            take[0] = false;
            take[2] = false;
            take[4] = false;
        }
        trace = traces.get(&shift(position, Right)).unwrap_or(&b'#');
        if b"|LF#".contains(trace) {
            // Block to the right => exclude LF-
            take[2] = false;
            take[4] = false;
            take[5] = false;
        } else if trace != &b'.' {
            // exclude |J7
            take[0] = false;
            take[1] = false;
            take[3] = false;
        }

        let takes = take
            .into_iter()
            .enumerate()
            .filter(|(_, take)| *take)
            .map(|(i, _)| match i {
                0 => b'|',
                1 => b'J',
                2 => b'L',
                3 => b'7',
                4 => b'F',
                5 => b'-',
                _ => unreachable!(),
            });
        proposals.extend(takes);
    }

    fn connect(connects: &mut Connections, position_1: Position, position_2: Position) {
        if connects.contains_key(&position_1) && connects.contains_key(&position_2) {
            // p0 <=> p1 <=> p2 <=> p3
            let position_0 = connects.remove(&position_1).unwrap();
            let position_3 = connects.remove(&position_2).unwrap();
            connects.insert(position_0, position_3);
            connects.insert(position_3, position_0);
        } else if connects.contains_key(&position_1) {
            // p0 <=> p1 <=> p2
            let position_0 = connects.remove(&position_1).unwrap();
            connects.insert(position_0, position_2);
            connects.insert(position_2, position_0);
        } else if connects.contains_key(&position_2) {
            // p1 <=> p2 <=> p3
            let position_3 = connects.remove(&position_2).unwrap();
            connects.insert(position_1, position_3);
            connects.insert(position_3, position_1);
        } else {
            connects.insert(position_1, position_2);
            connects.insert(position_2, position_1);
        }
    }

    fn fill(traces: &mut Traces, missing: &mut Positions, connects: &mut Connections) {
        let mut proposals = Proposals::new();
        let mut removed = Positions::new();
        loop {
            removed.clear();
            for position in missing.iter() {
                propose(traces, position, &mut proposals);
                if proposals.len() == 1 {
                    let trace = proposals[0];
                    traces.insert(*position, trace);
                    let (position_1, position_2) = to_positions(position, trace);
                    connect(connects, position_1, position_2);
                    removed.insert(*position);
                }
            }
            if removed.is_empty() {
                break;
            }
            missing.retain(|position| !removed.contains(position));
        }
    }

    fn connected(position_1: &Position, position_2: &Position) -> bool {
        dist(position_1, position_2) == 2
            && (position_1.0 != position_2.0 || position_1.1 % 2 == 1)
            && (position_1.1 != position_2.1 || position_1.0 % 2 == 1)
    }

    fn filter(connects: &Connections, position: &Position, trace: Trace) -> bool {
        let (position_1, position_2) = to_positions(position, trace);
        connects
            .get(&position_1)
            .is_none_or(|position| !connected(position, &position_2))
            && connects
                .get(&position_2)
                .is_none_or(|position| !connected(position, &position_1))
    }

    // Reading input
    let (mut traces, mut missing, mut connects) = input
        .lines()
        .enumerate()
        .flat_map(|(r, line)| {
            line.bytes()
                .enumerate()
                .filter(|(_, b)| b != &b'#')
                .map(move |(c, b)| ((r + 1, c + 1), b))
        })
        .fold(
            (Traces::new(), Positions::new(), Connections::new()),
            |(mut traces, mut missing, mut connects), (position, b)| {
                traces.insert(position, b);
                if b == b'.' {
                    missing.insert(position);
                } else {
                    let (position_1, position_2) = to_positions(&position, b);
                    connect(&mut connects, position_1, position_2);
                }
                (traces, missing, connects)
            },
        );

    // Part 1: first mandatory filling of missing traces
    fill(&mut traces, &mut missing, &mut connects);
    let solution_1 = timing(&traces);
    solution!(1, solution_1);
    assert_eq!(solution_1, 8091056495);

    // Part 2 strategy: try to fit in traces at the ends of the already
    // existing connections **without closing them** (that's an extra
    // condition). Then fill in madatory traces. Repeat until all traces are
    // found.
    let mut proposals = Proposals::new();
    let mut removed = Positions::new();
    loop {
        removed.clear();
        'outer: for position in missing.iter() {
            propose(&traces, position, &mut proposals);
            let (mut take, mut i_take) = (false, 0);
            for i in proposals
                .iter()
                .enumerate()
                .filter(|(_, trace)| filter(&connects, position, **trace))
                .map(|(i, _)| i)
            {
                if take {
                    continue 'outer;
                }
                (take, i_take) = (true, i);
            }
            if take {
                let trace = proposals[i_take];
                traces.insert(*position, trace);
                let (position_1, position_2) = to_positions(position, trace);
                connect(&mut connects, position_1, position_2);
                removed.insert(*position);
            }
        }
        if removed.is_empty() {
            break;
        }
        missing.retain(|position| !removed.contains(position));
        fill(&mut traces, &mut missing, &mut connects);
    }

    let solution_2 = timing(&traces);
    solution!(2, solution_2);
    assert_eq!(solution_2, 8792628563);
}

fn solution_08(input: &str) {
    // Preparation
    let mut lines = input.lines();
    let (_, seed) = lines.next().unwrap().split_once(": ").unwrap();
    let (_, pwd_start) = lines.next().unwrap().split_once(": ").unwrap();
    let (_, length) = lines.next().unwrap().split_once(": ").unwrap();
    let pwd_start = pwd_start.parse::<usize>().unwrap();
    let length = length.parse::<usize>().unwrap();
    let mut buf: Vec<char> = Vec::with_capacity(200);

    // Produce first 10_000 characters (mainly for 2. part)
    let mut chars: Vec<char> = Vec::with_capacity(10_000);
    chars.extend(seed.chars());
    let mut start = 0;
    while chars.len() <= 10_000 {
        buf.extend(chars[start..2 * start + 1].iter().rev());
        chars.extend(buf.iter());
        buf.clear();
        start += 1;
    }

    // Part 1: straight forward
    let solution_1: String = chars[pwd_start - 1..pwd_start - 1 + length]
        .iter()
        .collect();
    solution!(1, solution_1);
    assert_eq!(&solution_1, "qvbdtwnjwqjdtwqv");

    // Part 2: work back from endpoint
    let start = seed.len() - 1;
    let solution_2: String = (0..length)
        .map(|d| {
            let mut i = 100_000_000_000_000 + pwd_start - 1 + d;
            while i > 10_000 {
                // Determine in which step the char at index i was added: Solve
                //   i <= start + n * (n + 1) / 2
                //     => 0 <= 2 * (start - i) + n + n * n
                //     => 0 <= [-1 + sqrt(b + 8 (i - start)] / 2
                let n_f64 = (-1.0 + (1.0 + 8.0 * ((i - start) as f64)).sqrt()) / 2.0;
                let n = n_f64.ceil() as usize;
                i = start + n + (n * (n + 1) / 2) - i - 1;
            }
            chars[i]
        })
        .collect();
    solution!(2, solution_2);
    assert_eq!(&solution_2, "vbwtwnjvbdtqwnjv");
}

fn solution_07(input: &str) {
    // Helper function
    fn to_float_tuple(string: &str) -> [f64; 2] {
        string
            .split_once(',')
            .map(|(x, y)| [x.parse::<f64>().unwrap(), y.parse::<f64>().unwrap()])
            .unwrap()
    }

    // Sort input into the 3 categories with the relevant information
    let mut buf: Vec<&str> = Vec::with_capacity(6);
    let (ats, betweens, froms, variables) = input.lines().fold(
        (HashMap::new(), Vec::new(), Vec::new(), HashSet::new()),
        |(mut ats, mut betweens, mut froms, mut variables), line| {
            buf.extend(line.split_whitespace());
            match buf[..] {
                [p_at, _, "at", coordinates] => {
                    ats.insert(p_at, to_float_tuple(coordinates));
                }
                [p_between, _, "between", p0, _, p1] => {
                    betweens.push((p_between, p0, p1));
                    variables.extend([p_between, p0, p1]);
                }
                [p_to, _, delta, _, p_from] => {
                    froms.push((p_to, p_from, to_float_tuple(delta)));
                    variables.extend([p_to, p_from]);
                }
                _ => unreachable!(),
            }
            buf.clear();
            (ats, betweens, froms, variables)
        },
    );

    // Set up variables with position
    let len = variables.len();
    let (variables, positions) = ats
        .keys()
        .copied()
        .chain(variables.into_iter().filter(|v| !ats.contains_key(v)))
        .enumerate()
        .fold(
            (Vec::with_capacity(len), HashMap::with_capacity(len)),
            |(mut variables, mut positions), (i, var)| {
                variables.push(var);
                positions.insert(var, 2 * i);
                (variables, positions)
            },
        );

    // Build augmented matrix A|b: system of linear equations from the instructions
    // 1. the already set points
    let len = 2 * len + 1;
    let mut matrix = Vec::with_capacity(ats.len() + betweens.len() + froms.len());
    variables[..ats.len()]
        .iter()
        .flat_map(|var| {
            let (i, xy) = (positions[var], ats[var]);
            (0..2).map(move |di| (i + di, xy[di]))
        })
        .for_each(|(i, value)| {
            let mut row = vec![0.0; len];
            (row[i], row[len - 1]) = (1.0, value);
            matrix.push(row);
        });
    // 2. the "betweens": p1 + p2 = 2 * p_between => p1 - 2 * p_between + p2 = 0
    betweens
        .into_iter()
        .flat_map(|(p_between, p0, p1)| {
            let (i_between, i0, i1) = (positions[p_between], positions[p0], positions[p1]);
            (0..2).map(move |di| (i_between + di, i0 + di, i1 + di))
        })
        .for_each(|(i_between, i0, i1)| {
            let mut row = vec![0.0; len];
            (row[i0], row[i_between], row[i1]) = (1.0, -2.0, 1.0);
            matrix.push(row);
        });
    // 3. the "froms": p_to = p_from + (dx, dy) => p_to - p_from = (dx, dy)
    froms
        .into_iter()
        .flat_map(|(p_to, p_from, dxy)| {
            let (i_to, i_from) = (positions[p_to], positions[p_from]);
            (0..2).map(move |di| (i_to + di, i_from + di, dxy[di]))
        })
        .for_each(|(i_to, i_from, value)| {
            let mut row = vec![0.0; len];
            (row[i_to], row[i_from], row[len - 1]) = (1.0, -1.0, value);
            matrix.push(row);
        });

    // Gauss eleimination
    let mut pr = 0; // Pivot row
    for pc in 0..len - 1 {
        // Pivot column
        for r in pr..matrix.len() {
            // Find next pivot row
            let value = matrix[r][pc];
            if value == 0.0 {
                continue;
            }
            // If pivot row comes after current pivot row index: swap rows
            matrix.swap(r, pr);
            // Normalize pivot row
            for entry in matrix[pr].iter_mut().take(len).skip(pc) {
                *entry /= value;
            }
            // Eliminate values in pivot column
            for r in 0..matrix.len() {
                if r != pr {
                    let value = matrix[r][pc];
                    if value != 0.0 {
                        for j in pc..len {
                            matrix[r][j] -= value * matrix[pr][j];
                        }
                    }
                }
            }
            pr += 1;
            break;
        }
        if pr == matrix.len() {
            break;
        }
    }

    // Solving equations as far as possible
    let mut solved: HashMap<_, _> = variables[..ats.len()]
        .iter()
        .enumerate()
        .flat_map(|(i, var)| {
            ats[var]
                .iter()
                .enumerate()
                .map(move |(di, &value)| (2 * i + di, value))
        })
        .collect();
    loop {
        let num_solved = solved.len();
        for (r, row) in matrix.iter().enumerate().skip(2 * ats.len()) {
            // Check for rows with exactly one open variable
            let (mut count, mut c_first) = (0, 0);
            for (c, entry) in matrix[r].iter().enumerate().take(len - 1).skip(r) {
                if entry != &0.0 && !solved.contains_key(&c) {
                    count += 1;
                    if count == 1 {
                        c_first = c;
                    } else if count == 2 {
                        break;
                    }
                }
            }
            // If found resolve the open variable
            if count == 1 {
                let lhs: f64 = (r..len)
                    .filter(|c| c != &c_first && solved.contains_key(c))
                    .map(|c| row[c] * solved[&c])
                    .sum();
                solved.insert(c_first, (matrix[r][len - 1] - lhs) / matrix[r][c_first]);
            }
        }
        // Check for improvement: if none, no more variable can be resolved
        if num_solved == solved.len() {
            break;
        }
    }

    // Fetch the solutions for "SHOVEL" and "X"
    let (i_shovel, i_x) = (positions["SHOVEL"], positions["X"]);
    let solution_1 = format!("{:.0},{:.0}", solved[&i_shovel], solved[&(i_shovel + 1)]);
    solution!(1, solution_1);
    assert_eq!(&solution_1, "19811,18879");
    let solution_2 = format!("{:.0},{:.0}", solved[&i_x], solved[&(i_x + 1)]);
    solution!(2, solution_2);
    assert_eq!(&solution_2, "16335,17193");
}

fn solution_06(input: &str) {
    // Preparation
    fn to_coordinate(level: isize, step: isize, i: isize) -> (isize, isize) {
        if i < step {
            (level, level + i)
        } else if i < 2 * step {
            (level + i % step, level + step)
        } else if i < 3 * step {
            (level + step, level + step - i % step)
        } else {
            (level + step - i % step, level)
        }
    }

    fn rotate_90_degree(coordinate: (isize, isize), step: isize) -> (isize, isize) {
        (coordinate.1, step - coordinate.0)
    }

    // Build a graph out of the input
    let graph: HashMap<u16, HashSet<u16>> =
        input.lines().fold(HashMap::new(), |mut graph, line| {
            let (light_0, connects) = line.split_once('-').unwrap();
            let light_0 = light_0.parse::<u16>().unwrap();
            connects
                .split(',')
                .map(|light| light.parse::<u16>().unwrap())
                .for_each(|light_1| {
                    graph
                        .entry(light_0)
                        .or_insert(HashSet::new())
                        .insert(light_1);
                    graph
                        .entry(light_1)
                        .or_insert(HashSet::new())
                        .insert(light_0);
                });
            graph
        });

    // Special lights
    const TARGETS: [u16; 4] = [1, 2, 3, 2026];

    // Part 1 & 2

    // Peel layers of, from the outside in
    let mut targets: HashMap<u16, (isize, isize)> = HashMap::new();
    let mut remaining: HashSet<_> = graph.keys().copied().collect();
    let mut level = 0_isize;
    let mut corners = [0_u16; 4];
    let mut layer: HashSet<u16> = HashSet::new();
    let (mut last_1, mut last_2) = (0_u16, 0_u16);
    loop {
        // Build next layer and identify corners
        let mut c: usize = 0;
        layer.clear();
        remaining.iter().for_each(|light| {
            let count = graph[light]
                .iter()
                .filter(|light| remaining.contains(light))
                .count();
            if count <= 3 {
                if count == 2 {
                    corners[c] = *light;
                    c += 1;
                }
                layer.insert(*light);
            }
        });
        remaining.retain(|light| !layer.contains(light));

        if targets.len() < 4 {
            let mut last = corners[0];
            let mut i;
            // Pick normalizing start
            let step = layer.len() as isize / 4;
            if level == 0 {
                // Random choice for first pass
                if TARGETS.contains(&last) {
                    targets.insert(last, to_coordinate(level, step, 0));
                }
                layer.remove(&last);
                i = 1;
            } else {
                // Pick the first 2 lights that align with the last layer
                let corner = *corners // Start with corner that aligns
                    .iter()
                    .find(|corner| graph[&last_1].iter().any(|light| &light == corner))
                    .unwrap();
                if TARGETS.contains(&corner) {
                    targets.insert(corner, to_coordinate(level, step, 0));
                }
                layer.remove(&corner);
                last = *graph[&last_2] // Follow with light that alingns
                    .iter()
                    .find(|light| layer.contains(light))
                    .unwrap();
                last_1 = last;
                if TARGETS.contains(&last) {
                    targets.insert(last, to_coordinate(level, step, 1));
                }
                layer.remove(&last);
                i = 2;
            }
            // Go into layer as deep as needed (usually only 1 step)
            let check = TARGETS.iter().any(|target| layer.contains(target));
            'outer: while !layer.is_empty() {
                for &light in &graph[&last] {
                    if !layer.contains(&light) {
                        continue;
                    }
                    if i == 1 {
                        last_1 = light;
                    } else if i == 2 {
                        last_2 = light;
                        if !check {
                            break 'outer;
                        }
                    }
                    if TARGETS.contains(&light) {
                        targets.insert(light, to_coordinate(level, step, i));
                    }
                    layer.remove(&light);
                    last = light;
                    i += 1;
                    break;
                }
            }
        }

        if remaining.len() == 1 {
            let solution_1 = remaining.drain().next().unwrap();
            solution!(1, solution_1);
            assert_eq!(solution_1, 1282);
            break;
        }
        level += 1;
    }

    // Rotate and flip until it fits
    let step = graph.len().isqrt() as isize - 1;
    let (mut x, mut y, mut dx, mut dy);
    let mut solution_2 = "no solution".to_string();
    'outer: for n in 0..8 {
        if n == 4 {
            // Flip in 5. pass
            for c in TARGETS {
                (x, y) = targets[&c];
                targets.insert(c, (step - x, y));
            }
        } else if n > 0 {
            // Rotate if not 1. or 5. pass
            for c in TARGETS {
                targets.insert(c, rotate_90_degree(targets[&c], step));
            }
        }
        // Get shift from first coordinate
        (x, y) = targets[&1];
        (dx, dy) = (47 - x, 30 - y);
        // Shift 2 and 3 and check if it fits
        for (goal, c) in [(29, 59), (56, 35)].into_iter().zip(2..) {
            (x, y) = targets[&c];
            if (x + dx, y + dy) != goal {
                continue 'outer;
            }
        }
        // It fits: shift special coordinate
        (x, y) = targets[&2026];
        solution_2 = format!("{},{}", x + dx, y + dy);
        break;
    }

    solution!(2, solution_2);
    assert_eq!(solution_2, "42,37");
}

fn solution_05(input: &str) {
    // Preparation
    fn to_func(button: &str) -> Box<dyn Fn(usize) -> usize> {
        let button = &button[1..button.len() - 1];
        if button == "bksp" {
            Box::new(|n| n / 10)
        } else if button == "oct" {
            Box::new(|n| format!("{n:o}").parse::<usize>().unwrap())
        } else if let Some(number) = button.strip_prefix('*') {
            let m = number.parse::<usize>().unwrap();
            Box::new(move |n| n * m)
        } else if let Some(number) = button.strip_prefix('/') {
            let m = number.parse::<usize>().unwrap();
            Box::new(move |n| n / m)
        } else if let Some(i) = button.find("->") {
            let (d1, d2) = (button[..i].to_string(), button[i + 2..].to_string());
            Box::new(move |n| n.to_string().replace(&d1, &d2).parse::<usize>().unwrap())
        } else {
            let m = button.parse::<usize>().unwrap();
            let shift = 10_usize.pow(m.checked_ilog10().unwrap_or(0) + 1);
            Box::new(move |n| n * shift + m)
        }
    }

    let buttons: Vec<_> = input.split_whitespace().map(to_func).collect();

    // Part 1 & 2
    let mut buf = Vec::with_capacity(1_000); // Buffer for numbers swapping
    let sum: usize = (0..)
        .scan(
            (0, HashSet::new(), Vec::from([0])),
            |(sum, numbers, last_numbers), m| {
                (!last_numbers.is_empty()).then(|| {
                    buf.extend(
                        last_numbers
                            .drain(..)
                            .flat_map(|n| buttons.iter().map(move |f| f(n)))
                            .filter(|&n| {
                                if n < 10_000 && numbers.insert(n) {
                                    *sum += n;
                                    true
                                } else {
                                    false
                                }
                            }),
                    );
                    // Pit stop for part 1
                    if m == 2 {
                        let solution_1 = *sum;
                        solution!(1, solution_1);
                        assert_eq!(solution_1, 25836);
                    }
                    last_numbers.append(&mut buf);
                    *sum
                })
            },
        )
        .last()
        .unwrap();
    let solution_2 = sum;
    solution!(2, solution_2);
    assert_eq!(sum, 38417765);
}

fn solution_04(input: &str) {
    // Preparation
    let capacity = input.lines().map(|line| line.len()).sum();
    let mut pattern: Vec<u8> = Vec::with_capacity(capacity);
    let mut find = |line: &str| -> usize {
        (1..=line.len())
            .filter_map(|n| {
                if n == line.len() {
                    return Some(line.len());
                }
                pattern.clear();
                pattern.extend(line.bytes().take(n));
                (n..line.len())
                    .step_by(n)
                    .try_fold(pattern.len(), |len, m| {
                        line[m..(m + n).min(line.len())]
                            .bytes()
                            .enumerate()
                            .all(|(i, b)| {
                                if b != b'?' && pattern[i] != b {
                                    if pattern[i] != b'?' {
                                        return false;
                                    }
                                    pattern[i] = b;
                                }
                                true
                            })
                            .then_some(len)
                    })
            })
            .next()
            .unwrap()
    };

    // Part 1
    let solution_1: usize = input.lines().map(&mut find).sum();
    solution!(1, solution_1);
    assert_eq!(solution_1, 8144);

    // Part 2
    let input = input.lines().collect::<Vec<&str>>().join("");
    let solution_2 = find(&input);
    solution!(2, solution_2);
    assert_eq!(solution_2, 1932);
}

fn solution_03(input: &str) {
    // Preparation
    let map: Vec<_> = input.lines().map(|line| line.as_bytes()).collect();
    let (rows, cols) = (map.len(), map[0].len());

    // Part 1
    let solution_1 = input
        .lines()
        .enumerate()
        .flat_map(|(r0, line)| {
            line.bytes()
                .enumerate()
                .filter(|(_, b)| b == &b'#')
                .flat_map(move |(c0, _)| {
                    (1..(rows - r0).min(cols - c0)).map(move |drc| (r0, c0, drc))
                })
        })
        .filter(|&(r0, c0, drc)| {
            map[r0 + drc][c0] == b'#'
                && map[r0][c0 + drc] == b'#'
                && map[r0 + drc][c0 + drc] == b'#'
        })
        .count();
    solution!(1, solution_1);
    assert_eq!(solution_1, 306);

    // Part 2
    let solution_2 = input
        .lines()
        .enumerate()
        .flat_map(|(r0, line)| {
            line.bytes()
                .enumerate()
                .filter(|(_, b)| b == &b'#')
                .flat_map(move |(c0, _)| {
                    (0..(rows - r0).min(c0 + 1)).flat_map(move |dr| {
                        (1..(cols - c0).min(rows - r0 - dr)).map(move |dc| (r0, c0, dr, dc))
                    })
                })
        })
        .filter(|&(r0, c0, dr, dc)| {
            map[r0 + dr][c0 + dc] == b'#'
                && map[r0 + dr + dc][c0 + dc - dr] == b'#'
                && map[r0 + dc][c0 - dr] == b'#'
        })
        .count();
    solution!(2, solution_2);
    assert_eq!(solution_2, 1254);
}

fn solution_02(input: &str) {
    // Preparation
    const COLORS: &str = "roygbv";

    // Part 1
    let mut colors = COLORS.bytes().cycle();
    let _ = colors.next();
    let solution_1: usize = input
        .bytes()
        .map(|b0| colors.by_ref().take_while(|b1| b1 != &b0).count())
        .sum::<usize>()
        + input.len();
    solution!(1, solution_1);
    assert_eq!(solution_1, 3937);

    // Part 2
    let counts = input.bytes().fold(HashMap::new(), |mut counts, c| {
        *counts.entry(c).or_insert(0) += 1;
        counts
    });
    let solution_2 = COLORS
        .bytes()
        .rev()
        .fold((6, 0), |(dist, steps), b| match counts.get(&b) {
            Some(count) => (5, steps + dist + (*count - 1) * 6),
            None => (dist - 1, steps),
        })
        .1;
    solution!(2, solution_2);
    assert_eq!(solution_2, 6397);
}

fn solution_01(input: &str) {
    // Preparation
    let mut counts: Vec<_> = input
        .lines()
        .fold(HashMap::new(), |mut counts, line| {
            *counts.entry(line).or_insert(0) += 1;
            counts
        })
        .into_iter()
        .map(|(n_str, count)| (count, n_str))
        .collect();
    counts.sort_unstable();

    // Part 1
    let solution_1: u32 = counts[counts.len() - 3..]
        .iter()
        .map(|(_, n_str)| n_str.parse::<u32>().unwrap())
        .product();
    solution!(1, solution_1);
    assert_eq!(solution_1, 82169685);

    // Part 2
    let solution_2: u32 = counts[..3]
        .iter()
        .map(|(_, n_str)| n_str.parse::<u32>().unwrap())
        .product();
    solution!(2, solution_2);
    assert_eq!(solution_2, 201179790);
}
