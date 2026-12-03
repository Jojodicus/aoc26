pub fn solve(input: &str) -> (usize, usize) {
    let processed: Vec<Vec<bool>> = input
        .lines()
        .map(|r| r.bytes().map(|c| c == b'#').collect())
        .collect();

    let width = processed[0].len();

    let mut part1 = 0;
    let mut part2 = 0;

    for (r, line) in processed.iter().enumerate() {
        for (c, value) in line.iter().enumerate() {
            // no tree :(
            if !value {
                continue;
            }

            // check all trees top left of us
            for (r2, line2) in processed[..=r].iter().enumerate() {
                for (c2, value2) in line2[..c].iter().enumerate() {
                    // pretty empty here eh
                    if !value2 {
                        continue;
                    }

                    // calculate x and y diff
                    let dy = r - r2; // >=0
                    let dx = c - c2; // >0

                    // above top edge or over right edge
                    if r2 < dx || c + dy >= width {
                        continue;
                    }

                    // now check for two trees spaced apart from the original two
                    if processed[r2 - dx][c2 + dy] && processed[r - dx][c + dy] {
                        part2 += 1;
                        if dy == 0 {
                            part1 += 1;
                        }
                    }
                }
            }
        }
    }

    (part1, part2)
}

#[cfg(test)]
mod test {
    use std::fs::read_to_string;

    use super::*;

    #[test]
    fn p1() {
        let results = [1, 1, 1, 1, 2, 2, 2, 2, 5, 30];
        for i in 1..=10 {
            let input = read_to_string(format!("examples/day03/{i}.txt")).unwrap();
            assert_eq!(solve(&input).0, results[i - 1], "input: {i}\n{input}");
        }
    }

    #[test]
    fn p2() {
        let results = [
            (1, 1),
            (11, 1),
            (12, 1),
            (13, 1),
            (9, 6),
            (14, 6),
            (4, 5),
            (15, 196),
        ];
        for (example, result) in results {
            let input = read_to_string(format!("examples/day03/{example}.txt")).unwrap();
            assert_eq!(solve(&input).1, result, "input: {example}\n{input}");
        }
    }
}
