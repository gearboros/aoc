use aoc_25_10::press_the_button;

fn main() {
    let input = include_str!("input");
    let (part1, part2) = press_the_button(&input);
    println!("part 1: {}", part1);
    println!("part 2: {}", part2);
}
