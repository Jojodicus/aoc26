pub fn solve(input: &str) -> (String, String) {
    let (seed, start, length) = process(input);
    (
        password(&seed, start, length),
        password(&seed, start + 100000000000000, length),
    )
}

fn process(input: &str) -> (String, usize, usize) {
    let mut split = input.lines().map(|l| l.split_once(": ").unwrap().1);
    (
        split.next().unwrap().to_string(),
        split.next().unwrap().parse().unwrap(),
        split.next().unwrap().parse().unwrap(),
    )
}

fn password(seed: &str, start: usize, length: usize) -> String {
    let mut chars = vec![];
    for i in start..start + length {
        chars.push(secret(seed, i - 1));
    }
    chars.iter().collect()
}

fn secret(seed: &str, pos: usize) -> char {
    if pos < seed.len() {
        return seed.chars().nth(pos).unwrap();
    }

    // after the seed, the password is appended with length of the triangular numbers
    let over = pos - seed.len();
    let trig = |x| (x * (x + 1)) / 2;
    let mut n: usize = 0;
    for i in 1.. {
        if trig(i) > over {
            n = i - 1;
            break;
        }
    }

    // within each section between one of those numbers and the next, the sequence is flipped
    // 2*n because we both add 2 each round (one from starting a new sequence at the next char,
    // and from making the new sequence one longer each step)
    let x = over - trig(n);
    secret(seed, 2 * n - x)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn p1() {
        assert_eq!(password("abcde", 60, 8), "dceacbed");
    }

    #[test]
    fn p2() {
        assert_eq!(password("abcde", 100000000000060, 8), "edebcaac");
    }
}
