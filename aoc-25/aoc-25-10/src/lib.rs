use std::collections::{HashMap, VecDeque};
use good_lp::{constraint, microlp as default_solver, variable, Expression, ProblemVariables, Solution, SolverModel, Variable};
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use itertools::Itertools;

#[derive(Debug, Clone)]
struct Machine {
    light: Vec<bool>,
    ops: Vec<Vec<usize>>,
    joltage: Vec<usize>,
}

pub fn press_the_button(input: &str) -> (usize, usize) {
    let machines = input
        .lines()
        .map(|line| {
            let mut things = line.split_whitespace().collect::<Vec<&str>>();
            let first = things.remove(0);
            let last = things.pop().unwrap();
            let light = &first[1..first.len() - 1]
                .chars()
                .map(|c| match c {
                    '.' => false,
                    '#' => true,
                    _ => panic!("bad char: {}", c),
                })
                .collect::<Vec<bool>>();
            let joltage = &last[1..last.len() - 1]
                .split(',')
                .map(|c| c.parse::<usize>().unwrap())
                .collect::<Vec<usize>>();
            let ops = things
                .iter()
                .map(|op| {
                    let numbers = &op[1..op.len() - 1];
                    numbers
                        .split(',')
                        .map(|c| c.parse::<usize>().unwrap())
                        .collect::<Vec<usize>>()
                })
                .collect::<Vec<Vec<usize>>>();
            Machine {
                light: light.clone(),
                ops,
                joltage: joltage.clone(),
            }
        })
        .collect::<Vec<Machine>>();
    // dbg!(&machines);

    let part1: usize = machines
        .par_iter()
        .map(|machine| {
            let combinations: Vec<Vec<&Vec<usize>>> = machine
                .ops
                .iter()
                .powerset()
                .skip(1) // exclude empty set
                .sorted_by_key(|v| v.len())
                .collect();

            combinations
                .par_iter()
                .find_map_first(|combo| {
                    // we just try every combination of operations
                    // we don't need to test multiple uses of the same op
                    // because even runs of an op cancels out, due to only testing true/false
                    let mut t = vec![false; machine.light.len()];
                    for &op in combo {
                        for idx in op {
                            t[*idx] = !t[*idx];
                        }
                    }
                    if t == machine.light {
                        return Some(combo.len());
                    }
                    None
                })
                .unwrap()
        })
        .sum();

    // let machine = machines[2].clone();
    // let part2 = bfs(&machine.joltage, &machine.ops).unwrap();
    // let mut part2 = 0;
    // for machine in machines {
    //     part2 += bfs(&machine.joltage, &machine.ops).unwrap_or(0);;
    // }
    let part2: usize = machines
        .par_iter()
        .map(|machine| solve_with_lp(&machine.joltage, &machine.ops).unwrap())
        .sum();

    (part1, part2)
}

// import solution
fn solve_with_lp(solution: &Vec<usize>, operations: &Vec<Vec<usize>>) -> Option<usize> {
    let num_buttons = operations.len();
    let num_counters = solution.len();

    let mut vars = ProblemVariables::new();

    // we save the amounts a button is pressed in the vector
    // and tell the solver to minimize the sum of the vector
    let button_press_counts: Vec<Variable> = (0..num_buttons)
        .map(|_| vars.add(variable().integer().min(0)))
        .collect();
    let objective: Expression = button_press_counts.iter().sum();
    let mut problem = vars.minimise(objective).using(default_solver);

    // create a constraint for every solution value and add to the problem.
    for counter_idx in 0..num_counters {
        let target = solution[counter_idx] as i32;

        let mut counter_expr = Expression::from(0);
        for (button_idx, op) in operations.iter().enumerate() {
            if op.contains(&counter_idx) {
                counter_expr = counter_expr + button_press_counts[button_idx];
            }
        }

        problem = problem.with(constraint!(counter_expr == target));
    }

    let solution_result = problem.solve();

    match solution_result {
        Ok(sol) => {
            let total: f64 = button_press_counts.iter()
                .map(|&var| sol.value(var))
                .sum();
            Some(total.round() as usize)
        }
        Err(_) => None,
    }
}

// technically works, but takes forever.
#[allow(unused)]
fn bfs(solution: &Vec<usize>, operations: &Vec<Vec<usize>>) -> Option<usize> {
    let mut queue = VecDeque::new();
    let mut cache = HashMap::new();

    // queue with result at first and the ops and their counts as second tuple element
    // starting with just 0, 0 ... len of solution.
    queue.push_back((vec![0; solution.len()], vec![0; operations.len()]));
    cache.insert(vec![0; solution.len()], 0);

    while let Some((state, ops_used)) = queue.pop_front() {
        if state == *solution {
            return Some(ops_used.iter().sum());
        }

        // brute force
        for (idx, op) in operations.iter().enumerate() {
            let mut new_state = state.clone();
            for &j in op {
                new_state[j] += 1;
            }

            // no negative ops => stop the moment we aer over any.
            if new_state.iter().zip(solution).any(|(a, b)| a > b) {
                continue;
            }

            let currently_used = ops_used.iter().sum::<usize>() + 1;
            if cache
                .get(&new_state)
                .map_or(true, |&prev| currently_used < prev)
            {
                cache.insert(new_state.clone(), currently_used);
                let mut new_ops = ops_used.clone();
                new_ops[idx] += 1;
                queue.push_back((new_state, new_ops));
            }
        }
    }

    Some(0)
}

#[cfg(test)]
mod tests {
    use crate::press_the_button;

    #[test]
    fn test_press_the_button() {
        let input = include_str!("testinput");
        assert_eq!(press_the_button(&input), (7, 33));
    }

    #[test]
    fn real_press_the_button() {
        let input = include_str!("input");
        assert_eq!(press_the_button(&input), (502, 21467));
    }
}