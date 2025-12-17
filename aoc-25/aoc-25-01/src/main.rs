use aoc_25_01::find_password;

fn main() {
    let input = include_str!("input");
    let password = find_password(input);
    println!("Part 1: {}", password.0);
    println!("Part 2: {}", password.1);
}