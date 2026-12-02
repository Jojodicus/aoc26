pub fn solve(input: &str) -> (usize, usize) {
    let mut processed = process(input);
    (part1(&processed), part2(&mut processed))
}

fn process(input: &str) -> Vec<usize> {
    input
        .trim()
        .bytes()
        .map(|x| match x {
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            b'r' => 6, // not 0 because of part2
            _ => unreachable!(),
        })
        .collect()
}

fn part1(input: &[usize]) -> usize {
    let mut pos: usize = 6; // r
    let mut sum: usize = 0;

    for &next in input {
        sum += 6 - (pos + 6 - next).rem_euclid(6);
        pos = next;
    }

    sum
}

fn part2(input: &mut [usize]) -> usize {
    input.sort_unstable_by_key(|&x| std::cmp::Reverse(x));
    part1(input)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn p1() {
        for (input, expected) in [
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ] {
            assert_eq!(solve(input).0, expected, "input: {input}");
        }
    }

    #[test]
    fn p2() {
        for (input, expected) in [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ] {
            assert_eq!(solve(input).1, expected, "input: {input}");
        }
    }
}
