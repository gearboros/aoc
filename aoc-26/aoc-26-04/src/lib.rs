pub fn solve(input: &str) -> (usize, usize) {
    let mut count = 0;
    let valid_chars = ['r', 'o', 'y', 'g', 'b', 'v'];
    for line in input.lines() {
        let rep = find_repeating_string(line, &valid_chars);
        count += rep.len();
    }
    let long_line: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    let rep = find_repeating_string(&long_line, &valid_chars);
    (count, rep.len())
}

fn find_repeating_string(line: &str, valid_chars: &[char; 6]) -> String {
    let chars = line.chars().collect::<Vec<char>>();
    let mut idx = 0;
    let mut cand = String::new();
    loop {
        if idx >= chars.len() {
            return cand;
        } else {
            if chars[idx] == '?' {
                let mut best: Option<String> = None;
                for c in valid_chars {
                    let mut newline = chars.clone();
                    newline[idx] = *c;
                    let newline: String = newline.iter().collect();
                    let r = find_repeating_string(&newline, valid_chars);
                    if best.as_ref().map_or(true, |b| r.len() < b.len()) {
                        best = Some(r);
                    }
                }
                return best.unwrap();
            } else {
                cand.push(chars[idx]);
                idx += 1;
            }
        }
        let mut test = cand.clone();
        let cand_works: bool = loop {
            test.push_str(&cand);
            if test.len() >= line.len() {
                break pattern_match(&line, &test);
            }
        };
        if cand_works {
            return cand;
        }
        if cand.len() >= line.len() {
            return cand;
        }
    }
}

fn pattern_match(line: &&str, tests: &String) -> bool {
    let test_chars = tests.chars().collect::<Vec<char>>();
    for (idx, c) in line.chars().enumerate() {
        if c != '?' && c != test_chars[idx] {
            return false;
        }
    }
    true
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
        assert_eq!(solve(include_str!("input")), (0, 0));
    }
}
