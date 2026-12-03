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

    let mut squares = 0;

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

    let mut rotated = 0;

    // for each tree, assume it's the top left corner and check the associated squares
    for &(x, y) in &trees {
        for dx in 1..length - x.max(y) {
            let max_dy = x.min(length - y - dx - 1);
            for dy in 0..=max_dy {
                let q = (x + dx, y + dy);
                let s = (x - dy, y + dx);
                let r = (x + dx - dy, y + dx + dy);
                if grid[calc_idx_from_coords(q, length)]
                    && grid[calc_idx_from_coords(s, length)]
                    && grid[calc_idx_from_coords(r, length)] {
                    rotated += 1;
                }
            }
        }
    }

    (squares, rotated)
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
