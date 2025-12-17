use aoc_25_06::do_the_math;

fn main() {
    let input = include_str!("input");
    let (part1, part2) = do_the_math(input);
    println!("{}", part1);
    println!("{}", part2);
}

