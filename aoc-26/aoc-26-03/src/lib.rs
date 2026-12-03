use itertools::Itertools;

pub fn solve(input: &str) -> (usize, usize) {
    let length = input.lines().filter(|line| !line.trim().is_empty()).count();
    // no need for a set or hash, vec<bool> bool with every point in the grid being an entry
    // '.' = false, '#' = true. Can lookup any tree by calculating grid idx from x & y.
    let grid: Vec<bool> = input.lines()
        .filter(|line| !line.trim().is_empty())
        .enumerate()
        .flat_map(|(_, line)| {
            line.chars()
                .map(|c| c == '#')
        })
        .collect();

    // Plus a list of trees for iterating, could also be built in a one loop with the grid
    let trees: Vec<(usize, usize)> = grid
        .iter()
        .positions(|&b| b)
        .map(|i| calc_coords_from_idx(length, i))
        .collect();

    let mut squares = 0;;

    // from each tree, check all possible squares going right and down if their corners are trees
    for tree in trees.iter() {
        let x = tree.0;
        let y = tree.1;
        for i in 1..(length - tree.0) {
            if check_tree(&grid, (x, y+i), length)
                && check_tree(&grid, (x+i, y), length)
                && check_tree(&grid, (x+i, y+i), length) {
                squares += 1;
            }
        }
    }

    // negative coordinates => false, positive coordinates => check
    let in_trees = |(x, y): (isize, isize)| match (usize::try_from(x), usize::try_from(y)) {
        (Ok(x), Ok(y)) => x < length && y < length && check_tree(&grid, (x, y), length),
        _ => false,
    };

    let mut rotated = 0;

    // check each pair for associated corners for a square. Finds each square 4 times.
    for (t1, t2) in trees.iter().cartesian_product(trees.iter()).filter(|(a, b)| a != b) {
        let x1 = t1.0 as isize;
        let x2 = t2.0 as isize;
        let y1 = t1.1 as isize;
        let y2 = t2.1 as isize;

        let dx: isize = x1 - x2;
        let dy: isize = y1 - y2;

        let v = (-dy, dx);

        let t3 = (x1 + v.0, y1 + v.1);
        let t4 = (x2 + v.0, y2 + v.1);

        if in_trees(t3) && in_trees(t4) {
            rotated += 1;
        }
    }

    (squares, rotated / 4)
}

fn check_tree(grid: &Vec<bool>, p1: (usize, usize), length: usize) -> bool {
    let i = calc_idx_from_coords((p1.0, p1.1), length);
    i < grid.len() && grid[i]
}

// vec<bool> a flattened grid, where every grid coord is display by one idx value:
// idx % length => x, idx / length => y
fn calc_coords_from_idx(length: usize, i: usize) -> (usize, usize) {
    (i % length, i / length)
}


fn calc_idx_from_coords(p0: (usize, usize), length: usize) -> usize {
    p0.1 * length + p0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAPS1: &[&str] = &[
        r#"
#...#
.....
.....
.....
#...#
    "#,
r#"
.#..#
.....
.....
.#..#
.....
    "#,
r#"
.....
.....
.##..
.##..
.....
    "#,
r#"
#.###
.##.#
##.##
.#.#.
.##.#
    "#,
r#"
#..#
.##.
.##.
#..#
    "#,
r#"
#...#
.....
..#.#
.....
#.#.#
    "#,
r#"
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
    "#,
r#"
.##..
.##.#
.....
#.##.
..##.
    "#,
r#"
#.#.#
.....
#.#.#
.....
#.#.#
    "#,
r#"
#####
#####
#####
#####
#####
    "#,
    ];


    const MAPS2: &[&str] = &[
        r#"
#...#
.....
.....
.....
#...#
    "#,
        r#"
.#...
....#
.....
#....
...#.
    "#,
        r#"
..#..
.....
#...#
.....
..#..
    "#,
        r#"
....#..
.......
#......
.......
......#
.......
..#....
    "#,
        r#"
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
    "#,
        r#"
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
    "#,
        r#"
#.###
.##.#
##.##
.#.#.
.##.#
    "#,
        r#"
#######
#######
#######
#######
#######
#######
#######
    "#,
    ];



    #[test]
    fn test_input() {
        let results = [1,1,1,1,2,2,2,2,5,30];
        for (idx, map) in MAPS1.iter().enumerate() {
            assert_eq!(solve(map).0, results[idx]);
        }
        let results = [1,1,1,1,6,6,5,196];
        for (idx, map) in MAPS2.iter().enumerate() {
            assert_eq!(solve(map).1, results[idx]);
        }
    }

    #[test]
    fn real() {
        let input = include_str!("input");
        assert_eq!(solve(input), (275, 906));
    }
}
