use std::collections::HashMap;
use itertools::Itertools;

pub fn solve(input: &str) -> (i32, i32) {
    let counts: HashMap<&str, i32> = input.lines().fold(HashMap::new(), |mut map, line| {
        *map.entry(line).or_insert(0) += 1;
        map
    });

    let sorted: Vec<i32> = counts
        .into_iter()
        .sorted_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)))
        .map(|(k, _)| k.parse().unwrap())
        .collect();

    let part1 = sorted.iter().take(3).product();
    let part2 = sorted.iter().rev().take(3).product();

    (part1, part2)
}

#[cfg(test)]
mod tests {
    use crate::solve;

    #[test]
    fn testinput_1() {
        let input = include_str!("testinput");
        assert_eq!(solve(input), (186276, 193050));
    }

    #[test]
    fn realinput_1() {
        let input = include_str!("input");
        assert_eq!(solve(input), (51261734, 317759715));
    }
}
