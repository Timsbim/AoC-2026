#![allow(dead_code, unused)]

use std::collections::{HashMap, HashSet};
use std::fmt::Write;
use std::fs::File;
use std::io::Read;

fn main() {
    // Preparation: set up buffers
    let mut file_path = String::with_capacity(16);
    let mut input = String::with_capacity(2_usize.pow(16));

    // Go over the days
    for (func, day) in [
            day_01,
            day_02,
            day_03,
            day_04,
            day_05,
            day_06,
            day_07,
            day_08,
        ].into_iter()
        .zip(1..)
    {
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
        println!("Day {day}:");
        func(&input);
    }
}

fn day_08(input: &str) {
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
    let solution_1: String = chars[pwd_start - 1 .. pwd_start - 1 + length]
        .iter()
        .collect();
    println!(" 1.) {solution_1}");
    assert_eq!(&solution_1, "qvbdtwnjwqjdtwqv");

    // Part 2: work back from endpoint
    let start = seed.len() - 1;
    let solution_2: String = (0..length)
        .map(|d| {
            let mut i = 100_000_000_000_000 + pwd_start - 1 + d;
            while i > 10_000 {
                /*
                    Determine in which step the char at index i was added:
                    Solve: i <= start + n * (n + 1) / 2
                        => 0 <= 2 * (start - i) + n + n * n
                        => 0 <= [-1 + sqrt(b + 8 (i - start)] / 2
                */
                let n_f64 = (-1.0 + (1.0 + 8.0 * ((i - start) as f64)).sqrt()) / 2.0;
                let n = n_f64.ceil() as usize;
                i = start + n + (n * (n + 1) / 2) - i - 1;
            }
            chars[i]
        })
        .collect();
    println!(" 2.) {solution_2}");
    assert_eq!(&solution_2, "vbwtwnjvbdtqwnjv");
}

fn day_07(input: &str) {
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
                    variables.extend([p_between, p0, p1].into_iter());
                }
                [p_to, _, delta, _, p_from] => {
                    froms.push((p_to, p_from, to_float_tuple(delta)));
                    variables.extend([p_to, p_from].into_iter());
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
            for j in pc..len {
                matrix[pr][j] /= value;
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
        for r in 2 * ats.len()..matrix.len() {
            // Check for rows with exactly one open variable
            let (mut count, mut c_first) = (0, 0);
            for c in r..len - 1 {
                if matrix[r][c] != 0.0 && !solved.contains_key(&c) {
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
                    .map(|c| matrix[r][c] * solved[&c])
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
    println!(" 1.) {solution_1}");
    assert_eq!(&solution_1, "19811,18879");
    let solution_2 = format!("{:.0},{:.0}", solved[&i_x], solved[&(i_x + 1)]);
    println!(" 2.) {solution_2}");
    assert_eq!(&solution_2, "16335,17193");
}

fn day_06(input: &str) {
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
            let mut i = 1_isize;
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
            let center = remaining.drain().next().unwrap();
            println!(" 1.) {center}");
            assert_eq!(center, 1282);
            break;
        }
        level += 1;
    }

    // Rotate and flip until it fits
    let step = graph.len().isqrt() as isize - 1;
    let (mut x, mut y, mut dx, mut dy) = (0_isize, 0_isize, 0_isize, 0_isize);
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

    println!(" 2.) {solution_2}");
    assert_eq!(solution_2, "42,37");
}

fn day_05(input: &str) {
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
                        println!(" 1.) {}", *sum);
                        assert_eq!(*sum, 25836);
                    }
                    last_numbers.append(&mut buf);
                    *sum
                })
            },
        )
        .last()
        .unwrap();
    println!(" 2.) {sum}");
    assert_eq!(sum, 38417765);
}

fn day_04(input: &str) {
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
    let mut num_instr: usize = input.lines().map(&mut find).sum();
    println!(" 1.) {num_instr}");
    assert_eq!(num_instr, 8144);

    // Part 2
    let input = input.lines().collect::<Vec<&str>>().join("");
    num_instr = find(&input);
    println!(" 2.) {num_instr}");
    assert_eq!(num_instr, 1932);
}

fn day_03(input: &str) {
    // Preparation
    let map: Vec<_> = input.lines().map(|line| line.as_bytes()).collect();
    let (rows, cols) = (map.len(), map[0].len());

    // Part 1
    let mut num_squares = input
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
    println!(" 1.) {num_squares}");
    assert_eq!(num_squares, 306);

    // Part 2
    num_squares = input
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
    println!(" 2.) {num_squares}");
    assert_eq!(num_squares, 1254);
}

fn day_02(input: &str) {
    // Preparation
    const COLORS: &str = "roygbv";

    // Part 1
    let mut colors = COLORS.bytes().cycle();
    let _ = colors.next();
    let steps: usize = input
        .bytes()
        .map(|b0| colors.by_ref().take_while(|b1| b1 != &b0).count())
        .sum::<usize>()
        + input.len();
    println!(" 1.) {steps}");
    assert_eq!(steps, 3937);

    // Part 2
    let counts = input.bytes().fold(HashMap::new(), |mut counts, c| {
        *counts.entry(c).or_insert(0) += 1;
        counts
    });
    let steps = COLORS
        .bytes()
        .rev()
        .fold((6, 0), |(dist, steps), b| match counts.get(&b) {
            Some(count) => (5, steps + dist + (*count - 1) * 6),
            None => (dist - 1, steps),
        })
        .1;
    println!(" 2.) {steps}");
    assert_eq!(steps, 6397);
}

fn day_01(input: &str) {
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
    let mut solution: u32 = counts[counts.len() - 3..]
        .iter()
        .map(|(_, n_str)| n_str.parse::<u32>().unwrap())
        .product();
    println!(" 1.) {solution}");
    assert_eq!(solution, 82169685);

    // Part 2
    solution = counts[..3]
        .iter()
        .map(|(_, n_str)| n_str.parse::<u32>().unwrap())
        .product();
    println!(" 2.) {solution}");
    assert_eq!(solution, 201179790);
}
