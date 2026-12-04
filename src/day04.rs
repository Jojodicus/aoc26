pub fn solve(input: &str) -> (usize, usize) {
    let mut p1 = 0;
    let mut monster: String = "".to_owned();

    for line in input.lines() {
        p1 += min_instr(line);
        monster += line;
    }

    (p1, min_instr(&monster))
}

fn min_instr(input: &str) -> usize {
    'outer: for instr_len in 1..input.len() {
        // stack input vertically, cut in slices of `instr_len` length
        // then check each column for matching (or `?`) characters
        for r in 0..instr_len {
            let mut char = b'?';
            for c in input.bytes().skip(r).step_by(instr_len) {
                if char == b'?' {
                    char = c;
                    continue;
                }
                if c == b'?' {
                    continue;
                }
                if c != char {
                    continue 'outer;
                }
            }
        }
        return instr_len;
    }

    input.len()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn p1() {
        for (input, expected) in [
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ] {
            assert_eq!(min_instr(input), expected, "input: {input}");
        }
    }

    #[test]
    fn p2() {
        assert_eq!(min_instr("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"), 16);
    }
}
