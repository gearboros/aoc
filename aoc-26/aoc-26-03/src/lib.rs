use rustc_hash::FxHashSet;
use itertools::Itertools;

pub fn solve(input: &str) -> (usize, usize) {
    // no need for a grid, just save tree locations
    let trees: FxHashSet<(usize, usize)> = input.lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .filter(|(_, c)| c == &'#')
                .map(move |(x, _)| (x, y))
        })
        .collect();
    let length = input.lines().filter(|line| !line.trim().is_empty()).count();

    let mut squares: FxHashSet<((usize, usize), (usize, usize))> = FxHashSet::default();

    // from each tree, check all possible squares going right and down if their corners are trees
    for tree in trees.iter() {
        let x = tree.0;
        let y = tree.1;
        for i in 1..(length - tree.0) {
            if trees.contains(&(x, y+i))
                && trees.contains(&(x+i, y))
                && trees.contains(&(x+i,y+i)) {
                squares.insert(((x,y), (x, y+i)));
            }
        }
    }

    // negative coordinates => false, positive coordinates => check
    let in_trees = |(x, y): (isize, isize)| match (usize::try_from(x), usize::try_from(y)) {
        (Ok(x), Ok(y)) => trees.contains(&(x, y)),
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

    (squares.len(), rotated / 4)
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
