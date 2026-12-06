use aoc_26_06::solve;

fn main() {
    let (part1, part2) = solve(include_str!("input"), 2026);
    println!("Part 1: {part1}");
    println!("Part 2: {},{}", part2.0, part2.1);
}
