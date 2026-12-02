pub fn solve(input: &str) -> (usize, usize) {
    let mut processed = process(input);
    (part1(&processed), part2(&mut processed))
}

fn process(input: &str) -> Vec<isize> {
    input
        .chars()
        .map(|x| match x {
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            'r' => 6, // not 0 because of part2
            _ => unimplemented!(),
        })
        .collect()
}

fn part1(input: &[isize]) -> usize {
    let mut pos: isize = 6; // r
    let mut sum: isize = 0;

    for &next in input {
        sum += 6 - (pos - next).rem_euclid(6);
        pos = next;
    }

    sum.try_into().unwrap()
}

fn part2(input: &mut [isize]) -> usize {
    input.sort_unstable_by_key(|&x| std::cmp::Reverse(x));
    part1(input)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn day02() {
        let mut sol: usize;
        // p1
        sol = solve("obbvb").0;
        assert_eq!(sol, 16);
        sol = solve("roygbv").0;
        assert_eq!(sol, 11);
        sol = solve("vbgyor").0;
        assert_eq!(sol, 30);
        sol = solve("vvvvvv").0;
        assert_eq!(sol, 35);
        // p2
        sol = solve("rybryb").1;
        assert_eq!(sol, 32);
        sol = solve("vrvbvg").1;
        assert_eq!(sol, 33);
        sol = solve("groovyyoyo").1;
        assert_eq!(sol, 55);
        sol = solve("roygbvroygbvroygbv").1;
        assert_eq!(sol, 103);
    }
}
