use aoc_25_08::doing_circuitry;

fn main() {
    let input = include_str!("input");
    let (part1, part2) = doing_circuitry(input, 1000);
    println!("part1: {}", part1);
    println!("part2: {}", part2);
}
