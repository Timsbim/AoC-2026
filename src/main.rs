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
    for (func, day) in [day_01, day_02, day_03, day_04, day_05, day_06]
        .into_iter()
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
    let graph: HashMap<u16, HashSet<u16>> = input
        .lines()
        .fold(
            HashMap::new(),
            |mut graph, line| {
                let (light_0, connects) = line.split_once('-').unwrap();
                let light_0 = light_0.parse::<u16>().unwrap();
                connects
                    .split(',')
                    .map(|light| light.parse::<u16>().unwrap())
                    .for_each(|light_1| {
                        graph.entry(light_0).or_insert(HashSet::new()).insert(light_1);
                        graph.entry(light_1).or_insert(HashSet::new()).insert(light_0);
                    });
                graph
            }
        );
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
        remaining
            .iter()
            .for_each(|light| {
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
            if level == 0 {  // Random choice for first pass
                if TARGETS.contains(&last) {
                    targets.insert(last, to_coordinate(level, step, 0));
                }
                layer.remove(&last);
                i = 1;
            } else {  // Pick the first 2 lights that align with the last layer
                let corner = *corners  // Start with corner that aligns
                    .iter()
                    .find(|corner| {
                        graph[&last_1].iter().any(|light| &light == corner)
                    })
                    .unwrap();
                if TARGETS.contains(&corner) {
                    targets.insert(corner, to_coordinate(level, step, 0));
                }
                layer.remove(&corner);
                last = *graph[&last_2]  // Follow with light that alingns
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
        if n == 4 {  // Flip in 5. pass
            for c in TARGETS {
                (x, y) = targets[&c];
                targets.insert(c, (step - x, y));
            }
        } else if n > 0 {  // Rotate if not 1. or 5. pass
            for c in TARGETS {
                targets.insert(c, rotate_90_degree(targets[&c], step));
            }
        }
        // Get shift from first coordinate
        (x, y) = targets[&1];
        (dx, dy) = (47 - x, 30 - y);
        // Shift 2 and 3 and check if it fits
        (x, y) = targets[&2];
        if (x + dx, y + dy) != (29, 59) {
            continue 'outer;
        }
        (x, y) = targets[&3];
        if (x + dx, y + dy) != (56, 35) {
            continue 'outer;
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
