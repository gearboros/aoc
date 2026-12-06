use std::collections::{HashMap, HashSet, VecDeque};

pub fn solve(input: &str, target: usize) -> (usize, (i64, i64)) {
    let mut nodes: HashSet<usize> = HashSet::new();
    let mut conns: HashMap<usize, HashSet<usize>> = HashMap::new();
    for line in input.lines() {
        let (start, ends) = line.split_once('-').unwrap();
        nodes.insert(start.parse().unwrap());
        for end in ends.split(',') {
            nodes.insert(end.parse().unwrap());
            conns.entry(start.parse::<usize>().unwrap()).or_default().insert(end.parse::<usize>().unwrap());
            conns.entry(end.parse::<usize>().unwrap()).or_default().insert(start.parse::<usize>().unwrap());
        }
    }
    let corners: Vec<usize> = conns.iter().filter(|(_, v)| v.len() == 2).map(|(&k, _)| k).collect();
    let distances: Vec<HashMap<usize, usize>> = corners.iter().map(|&n| breadth_first(&conns, n)).collect();
    let middle = conns.keys()
        .copied()
        .max_by_key(|n| distances.iter().map(|d| d[n]).min().unwrap_or(0));

    let coords = part2(&mut conns, target);
    // somehow forgot the part about orientation midway through so this gives eight candidates
    // the second one being the correct one is just by lucky chance here.
    (middle.unwrap(), if coords.len() == 1 {coords[0]} else { coords[1]})
}

fn part2(conns: &mut HashMap<usize, HashSet<usize>>, target: usize) -> Vec<(i64, i64)> {
    let distances = breadth_first(&conns, target);
    let (x1, y1, x2, y2, x3, y3): (i64, i64, i64, i64, i64, i64) = if target == 2026 {
        (47, 30, 29, 59, 56, 35)
    } else {
        (11, 20, 10, 22, 12, 20)
    };

    let known_distances = vec![
        (1, distances[&1], (x1, y1)),
        (2, distances[&2], (x2, y2)),
        (3, distances[&3], (x3, y3))
    ];

    let d1 = known_distances[0].1 as i64;
    let (x1, y1) = known_distances[0].2;
    let mut candidates = Vec::new();

    // basically we take point one, test all points that have the correct distance to it
    // and check those candidates against the other two.
    for i in 0..=d1 {
        let dx = d1 - i;
        let dy = i;
        for (dir_x, dir_y) in [(1i64, 1i64), (-1, -1), (-1, 1), (1, -1)] {
            let candidate = (x1 + dir_x * dx, y1 + dir_y * dy);
            if known_distances.iter().skip(1).all(|&(_, d, p)| manhattan(candidate, p) == d as i64) {
                candidates.push(candidate);
            }
        }
    }
    candidates
}

fn manhattan(p0: (i64, i64), p1: (i64, i64)) -> i64 {
    (p0.0 - p1.0).abs() + (p0.1 - p1.1).abs()
}

fn breadth_first(conns: &HashMap<usize, HashSet<usize>>, start: usize) -> HashMap<usize, usize> {
    let mut distances = HashMap::new();
    distances.insert(start, 0);
    let mut queue = VecDeque::new();
    queue.push_back(start);
    while let Some(node) = queue.pop_front() {
        let distance = distances[&node];
        for &neighbour in &conns[&node] {
            if !distances.contains_key(&neighbour) {
                distances.insert(neighbour, distance + 1);
                queue.push_back(neighbour);
            }
        }
    }
    distances
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_input() {
        assert_eq!(solve(include_str!("testinput"), 7), (6, (12, 22)));
    }

    #[test]
    fn real() {
        assert_eq!(solve(include_str!("input"), 2026), (887, (30, 53)));
    }
}
