use aoc_25_02::find_invalid;

fn main() {
    let input = include_str!("input");
    let (part1, part2) = find_invalid(input);
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
}
