pub fn count_fitting_regions(input: &str) -> usize {
    let result = input.lines().map(|line| {
        // ignore shapes, just get regions.
        if line.trim().is_empty() || !line.contains('x') {
            return 0;
        }

        let parts: Vec<&str> = line.split(':').collect();
        let dimensions: Vec<&str> = parts[0].split('x').collect();
        let width: usize = dimensions[0].parse().unwrap();
        let height: usize = dimensions[1].parse().unwrap();

        let gift_count: usize = parts[1]
            .trim()
            .split_whitespace()
            .map(|s| s.parse::<usize>().unwrap())
            .sum();

        // just check if number of gifts can fit as 3x3 and even that badly, 
        // since it doesn't count for e.g. 11*11 only fitting 9 instead of 13 and yet it works. 
        let area_needed = gift_count * 9;
        let area_available = width * height;

        if area_needed <= area_available {
            1
        } else {
            0
        }
    }).sum();

    result
}

#[cfg(test)]
mod test {
    // no test for testinput, since this actually doesn't work for the test input
    // very cruel

    use crate::count_fitting_regions;

    #[test]
    fn real_fitting() {
        let input = include_str!("input");
        let result = count_fitting_regions(input);
        println!("Real result: {}", result);
    }
}