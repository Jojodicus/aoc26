use std::collections::HashMap;

pub fn solve(input: &str) -> (usize, usize) {
    let processed = process(input);
    (part1(&processed), part2(&processed))
}

fn process(input: &str) -> Vec<(usize, usize)> {
    let mut counts: HashMap<usize, usize> = HashMap::new();

    for l in input.lines() {
        *counts.entry(l.parse().unwrap()).or_default() += 1;
    }

    let mut sorted: Vec<_> = counts.into_iter().collect();
    sorted.sort_unstable_by_key(|&(_, count)| count);
    sorted
}

fn part1(input: &[(usize, usize)]) -> usize {
    input.iter().rev().take(3).map(|&(val, _)| val).product()
}

fn part2(input: &[(usize, usize)]) -> usize {
    input.iter().take(3).map(|&(val, _)| val).product()
}

#[cfg(test)]
mod test {
    use std::fs::read_to_string;

    use super::*;

    #[test]
    fn day01() {
        let sol = solve(&read_to_string("examples/day01.txt").unwrap());
        assert_eq!(sol.0, 186276); // p1
        assert_eq!(sol.1, 193050); // p2
    }
}
