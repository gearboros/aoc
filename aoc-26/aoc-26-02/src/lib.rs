pub fn solve(input: &str) -> (usize, usize) {
    let _ = input;
    (0, 0)
}

#[cfg(test)]
mod tests {
    use crate::solve;

    #[test]
    fn testinput_1() {
        let input = include_str!("testinput");
        assert_eq!(solve(input), (0, 0));
    }
}
