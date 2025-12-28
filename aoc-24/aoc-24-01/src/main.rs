use aoc_24_01::distances;

fn main() {
    let input = include_str!("input");
    let (part1, part2) = distances(input);
    println!("{}", part1);
    println!("{}", part2);
}
