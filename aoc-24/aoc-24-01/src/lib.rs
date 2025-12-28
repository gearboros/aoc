use std::collections::{HashMap};

pub fn distances(input: &str) -> (i32, i32) {
    let (left, right, right_count) = parse_input(input);

    let part1 = left.iter()
        .zip(right.iter())
        .map(|(l, r)| (l-r).abs())
        .sum();

    let part2 = left.iter()
        .map(|l| {
            l * right_count.get(&l).unwrap_or(&0)
        })
        .sum();

    (part1, part2)
}

fn parse_input(input: &str) -> (Vec<i32>, Vec<i32>, HashMap<i32, i32>) {
    let mut left = Vec::new();
    let mut right = Vec::new();
    let mut right_count = HashMap::new();

    for line in input.lines() {
        let mut parts = line.split_whitespace();
        if let (Some(l), Some(r)) = (parts.next(), parts.next()) {
            if let (Ok(left_val), Ok(right_val)) = (l.parse::<i32>(), r.parse::<i32>()) {
                left.push(left_val);
                right.push(right_val);
                *right_count.entry(right_val).or_insert(0) += 1;

            }
        }
    }

    left.sort_unstable();
    right.sort_unstable();

    (left, right, right_count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_input() {
        let input = include_str!("testinput");
        let (part1, part2) = distances(input);
        assert_eq!(part1, 11);
        assert_eq!(part2, 31);
    }

    #[test]
    fn real_input() {
        let input = include_str!("input");
        let (part1, part2) = distances(input);
        assert_eq!(part1, 2815556);
        assert_eq!(part2, 23927637);
    }
}