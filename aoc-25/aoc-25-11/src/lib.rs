use std::collections::{HashMap, HashSet};

pub fn get_out(input: &str) -> (usize, usize) {
    let end = "out";

    let mut conns: HashMap<&str, Vec<&str>> = HashMap::new();

    input.lines().for_each(|line| {
        let (inp, out) = line.split_once(": ").unwrap();
        let outs = out.split(" ").collect::<Vec<_>>();
        conns.insert(inp, outs);
    });
    let mut visited: HashSet<&str> = HashSet::new();

    // don't mix part1 and part2 due to different test inputs.
    let part1 = if conns.contains_key("you") {
        dfs("you", end, &mut visited, &conns)
    } else {
        0
    };

    let required = HashSet::from(["fft", "dac"]);
    let mut visited: HashSet<&str> = HashSet::new();
    let mut seen_required: HashSet<&str> = HashSet::new();
    // memoization needed for part 2 to ever finish.
    let mut memo: HashMap<(Vec<&str>, &str), usize> = HashMap::new();

    let part2 = if conns.contains_key("svr") {
        dfs2(
            "svr",
            end,
            &mut visited,
            &conns,
            &required,
            &mut seen_required,
            &mut memo,
        )
    } else {
        0
    };

    (part1, part2)
}

fn dfs<'a>(
    curr: &'a str,
    end: &str,
    visited: &mut HashSet<&'a str>,
    conns: &HashMap<&str, Vec<&'a str>>,
) -> usize {
    if curr == end {
        return 1;
    }

    if visited.contains(curr) {
        // cycle detection
        return 0;
    }
    visited.insert(curr);

    let possible_conns = conns.get(curr).unwrap();
    //recursion time
    let count: usize = possible_conns
        .iter()
        .map(|neighbour| dfs(neighbour, end, visited, conns))
        .sum();

    visited.remove(curr);
    count
}

// this could theoretically also solve part 1.
fn dfs2<'a>(
    curr: &'a str,
    end: &str,
    visited: &mut HashSet<&'a str>,
    conns: &HashMap<&str, Vec<&'a str>>,
    required: &HashSet<&'a str>,
    seen_required: &mut HashSet<&'a str>,
    memo: &mut HashMap<(Vec<&'a str>, &'a str), usize>,
) -> usize {
    // there is probably a better way to hash/memoize this.
    let mut seen_vec: Vec<&str> = seen_required.iter().copied().collect();
    seen_vec.sort_unstable();
    let cache_key = (seen_vec, curr);

    if let Some(&result) = memo.get(&cache_key) {
        return result;
    }

    let is_required = required.contains(curr);
    if is_required {
        seen_required.insert(curr);
    }

    if curr == end {
        let valid = required.iter().all(|r| seen_required.contains(r));
        if is_required {
            seen_required.remove(curr);
        }
        return if valid { 1 } else { 0 };
    }

    // cycle detection
    // apparently the input is always a DAG, so this is probably pointless.
    if visited.contains(curr) {
        if is_required {
            seen_required.remove(curr);
        }
        return 0;
    }
    visited.insert(curr);

    let possible_conns = conns.get(curr).unwrap();
    let count: usize = possible_conns
        .iter()
        .map(|neighbour| {
            dfs2(
                neighbour,
                end,
                visited,
                conns,
                required,
                seen_required,
                memo,
            )
        })
        .sum();

    // cleanup
    visited.remove(curr);
    if is_required {
        seen_required.remove(curr);
    }

    let mut seen_vec: Vec<&str> = seen_required.iter().copied().collect();
    seen_vec.sort_unstable();
    memo.insert((seen_vec, curr), count);
    count
}

#[cfg(test)]
mod test {
    use crate::get_out;

    #[test]
    fn test_out() {
        let input = include_str!("testinput");
        let (part1, _part2) = get_out(input);
        assert_eq!(part1, 5);
        let input = include_str!("testinput2");
        let (_part1, part2) = get_out(input);
        assert_eq!(part2, 2);
    }
    #[test]
    fn real_out() {
        let input = include_str!("input");
        let (part1, part2) = get_out(input);
        assert_eq!(part1, 753);
        assert_eq!(part2, 450854305019580);
    }
}