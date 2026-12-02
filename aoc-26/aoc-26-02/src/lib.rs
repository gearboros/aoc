use std::collections::HashMap;
use itertools::Itertools;

pub fn solve(input: &str) -> (usize, usize) {
    let map: Vec<char> = "roygbv".chars().collect();

    // part1
    let mut idx = 0;
    let mut distance = 0;
    for op in input.chars() {
        let cmd_distance = calculate_distance(&map, op, idx);
        distance += cmd_distance;
        idx += cmd_distance;

    }

    // part2
    idx = 0;
    let mut max_distance = 0;
    let mut available_ops = input.chars().counts();
    // distance between two colors is always the same
    let mut calculated_distances: HashMap<(char, char), usize> = HashMap::new();
    let chars = ['r', 'y', 'g', 'b', 'v', 'o'];
    loop {
        let mut distances: HashMap<char, usize> = HashMap::new();
        let start = map[idx];

        if available_ops.values().all(|d| *d == 0) {
            break;
        }

        for pot_end in chars {
            // if available_ops[pot_end] == 0 -> color no longer available
            if available_ops.get(&pot_end).copied().unwrap_or(0) > 0 {
                if !calculated_distances.contains_key(&(start, pot_end)) {
                    calculated_distances.insert((start, pot_end), calculate_distance(&map, pot_end, idx));
                }

                distances.insert(pot_end, *calculated_distances.get(&(start, pot_end)).unwrap());
            } else {
                distances.insert(pot_end, 0);
            }
        }

        // move best char option
        let (&best_char, &best_distance) = distances.iter().max_by_key(|(_, v)| *v).unwrap();
        idx = (idx + best_distance) % map.len();
        max_distance += best_distance;

        available_ops.entry(best_char).and_modify(|v| *v -= 1);
    }
    (distance, max_distance)
}

fn calculate_distance(map: &[char], c: char, idx: usize) -> usize {
    let mut i = idx;
    let mut distance = 0;
    loop {
        distance += 1;
        i = (i + 1) % map.len();
        if map[i] == c {
            break;
        }
    }
    distance
}

#[cfg(test)]
mod tests {
    use crate::solve;

    #[test]
    fn testinput_1() {
        assert_eq!(solve("obbvb").0,16);
        assert_eq!(solve("roygbv").0, 11);
        assert_eq!(solve("vbgyor").0, 30);
        assert_eq!(solve("vvvvvv").0, 35);
        assert_eq!(solve("rybryb").1, 32);
        assert_eq!(solve("vrvbvg").1, 33);
        assert_eq!(solve("groovyyoyo").1, 55);
        assert_eq!(solve("roygbvroygbvroygbv").1, 103);
    }

    #[test]
    fn real() {
        let input = include_str!("input");
        let solved = solve(input);
        assert_eq!(solved.0, 3546);
        assert_eq!(solved.1, 5761);
    }
}
