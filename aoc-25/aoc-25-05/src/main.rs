use aoc_25_05::get_fresh_ids;

fn main() {
    let input = include_str!("input");
    let (part1, part2) = get_fresh_ids(input);
    println!("part1: {}", part1);
    println!("part2: {}", part2);
}
