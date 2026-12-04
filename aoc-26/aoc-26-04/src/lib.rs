pub fn solve(input: &str) -> (usize, usize) {
    let mut count = 0;
    for line in input.lines() {
        let rep = find_repeating_string(line);
        count += rep.len();
    }
    let long_line: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    let rep = find_repeating_string(&long_line);
    (count, rep.len())
}

fn find_repeating_string(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();

    // trying to find repeating patterns by building potential patterns from length 1 to max
    for cand_length in 1..=chars.len() {
        let mut cand = vec!['.'; cand_length];

        // we build the candidate by replacing . placeholders with actual chars where line has them
        // everything that is already replaced must match all upcoming idx % length checks
        let ok = chars.iter().enumerate().all(|(i, &c)| {
            if c == '?' {
                return true;
            }
            let slot = cand[i % cand_length];
            if slot == '.' {
                // our candidate is still not filled here and c is an actual char -> fill candidate
                cand[i % cand_length] = c;
                true
            } else {
                // candidate is filled here => must match, otherwise quit early
                slot == c
            }
        });

        if ok {
            // can still contain dots, but only length matters.
            return cand
                .into_iter()
                .collect();
        }
    }

    panic!("did not find a valid repetition")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_input() {
        assert_eq!(solve(include_str!("testinput")).0, 16);
        assert_eq!(solve(include_str!("testinput2")).1, 16);
    }

    #[test]
    fn real() {
        assert_eq!(solve(include_str!("input")), (8144, 1932));
    }
}
