use aoc_25_12::count_fitting_regions;

fn main() {
    let input = include_str!("input");
    let result = count_fitting_regions(&input);
    println!("{}", result);
}
