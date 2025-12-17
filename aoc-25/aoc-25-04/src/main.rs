use aoc_25_04::count_paper;

fn main() {
    let input = include_str!("input");
    let (part1, part2) = count_paper(input);
    println!("part1: {}", part1);
    println!("part2: {}", part2);
}
