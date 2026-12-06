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

    let coords = part2(&conns, target, corners);
    (middle.unwrap(), coords.unwrap())
}

fn part2(conns: &HashMap<usize, HashSet<usize>>, target: usize, corners: Vec<usize>) -> Option<(i64, i64)> {
    let oriented = get_any_grid_coords(conns, &corners);
    let (x1, y1, x2, y2, x3, y3): (i64, i64, i64, i64, i64, i64) = if target == 2026 {
        (47, 30, 29, 59, 56, 35)
    } else {
        (11, 20, 10, 22, 12, 20)
    };

    let known_distances = vec![
        (1, (x1, y1)),
        (2, (x2, y2)),
        (3, (x3, y3))
    ];
    let (anchor, (x1, y1)) = known_distances[0];

    // false, true => grid diagonally mirrored * the four directions => eight possible orientations.
    [false, true]
        .into_iter()
        .flat_map(|flip| [(1, 1), (1, -1), (-1, 1), (-1, -1)].map(move |(dir_x, dir_y)| (flip, dir_x, dir_y)))
        .find_map(|(flip, dir_x, dir_y)| {
            known_distances
                .iter()
                .all(|&(id, p)| {
                    let rotation = Rotation { flip, dir_x, dir_y };
                    // rotate all known distances by our anchor and see if the coords fit
                    get_anchored_coords(&oriented, anchor, (x1, y1), id, rotation) == p
                })
                .then(|| {
                    // if they all fit -> get target coords
                    let rotation = Rotation { flip, dir_x, dir_y };
                    get_anchored_coords(&oriented, anchor, (x1, y1), target, rotation)
                })
        })
}

fn get_any_grid_coords(conns: &HashMap<usize, HashSet<usize>>, corners: &Vec<usize>) -> HashMap<usize, (i64, i64)> {
    // let any corner be 0,0, find neighbour, take as initial orientation.
    let zero = corners[0];
    let from_zero = breadth_first(conns, zero);
    let neighbour_corner = *corners[1..].iter().min_by_key(|c| from_zero[c]).unwrap();
    let from_neighbour = breadth_first(conns, neighbour_corner);
    let w = from_zero[&neighbour_corner] as i64;

    // given this assumed orientation, give every usize a coordinate pair
    conns.keys()
        .map(|&id| {
            let da = from_zero[&id] as i64;
            let db = from_neighbour[&id] as i64;
            let u = (da - db + w) / 2;
            let v = da - u;
            (id, (u, v))
        })
        .collect()
}

fn get_anchored_coords(
    oriented: &HashMap<usize, (i64, i64)>,
    anchor: usize,
    (x1, y1): (i64, i64), // anchor coordinates.
    id: usize,
    rotation: Rotation
) -> (i64, i64) {
    let (a, b) = rotation.rotate(&oriented, anchor);
    let (ox, oy) = (x1 - a, y1 - b);
    let (a, b) = rotation.rotate(&oriented, id);
    (ox + a, oy + b)
}

#[derive(Copy, Clone)]
struct Rotation {
    flip: bool,
    dir_x: i64,
    dir_y: i64,
}

impl Rotation {
    fn rotate(&self, grid: &HashMap<usize, (i64, i64)>, id: usize) -> (i64, i64) {
        let (x, y) = grid[&id];
        let (x, y) = if self.flip { (y, x) } else { (x, y) };
        (self.dir_x * x, self.dir_y * y)
    }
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
