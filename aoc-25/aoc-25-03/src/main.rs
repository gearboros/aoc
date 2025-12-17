use aoc_25_03::calculate_voltage;

fn main() {
    let input = include_str!("input");
    let (part1, part2) = calculate_voltage(input);
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
}
