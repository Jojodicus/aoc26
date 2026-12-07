use std::collections::HashMap;

use nalgebra::{DMatrix, DVector};

pub fn solve(input: &str) -> (String, String) {
    let (m, bx, by, locations) = process(input);
    let svd = m.svd(true, true);
    let sol_x = svd.solve(&bx, 1e-9).unwrap();
    let sol_y = svd.solve(&by, 1e-9).unwrap();

    let shovel = *locations.get("SHOVEL").unwrap();
    let x = *locations.get("X").unwrap();
    let part1 = format!("{},{}", sol_x[shovel].round(), sol_y[shovel].round());
    let part2 = format!("{},{}", sol_x[x].round(), sol_y[x].round());
    (part1, part2)
}

#[derive(Clone, Debug, PartialEq)]
enum Hint {
    At((isize, isize)),
    From(String, (isize, isize)),
    Between(String, String),
}

fn process(
    input: &str,
) -> (
    DMatrix<f64>,
    DVector<f64>,
    DVector<f64>,
    HashMap<String, usize>,
) {
    // TODO: to_string
    let mut hints: Vec<(String, Hint)> = vec![];

    let mut next = 0;
    let mut locations = HashMap::new();
    let mut add_loc = |loc: &str| {
        locations.entry(loc.to_string()).or_insert_with(|| {
            next += 1;
            next - 1
        });
    };

    for line in input.lines() {
        let (location, instruction) = line.split_once(" is ").unwrap();

        let hint = if let Some(at) = instruction.strip_prefix("at ") {
            let (x, y) = at.split_once(",").unwrap();
            Hint::At((x.parse().unwrap(), y.parse().unwrap()))
        } else if let Some(between) = instruction.strip_prefix("between ") {
            let (a, b) = between.split_once(" and ").unwrap();
            add_loc(a);
            add_loc(b);
            Hint::Between(a.to_string(), b.to_string())
        } else {
            let (delta, other) = instruction.split_once(" from ").unwrap();
            let (s_dx, s_dy) = delta.split_once(",").unwrap();
            let (dx, dy): (isize, isize) = (s_dx.parse().unwrap(), s_dy.parse().unwrap());
            add_loc(other);
            Hint::From(other.to_string(), (dx, dy))
        };

        add_loc(location);
        hints.push((location.to_string(), hint));
    }

    let mut m = DMatrix::<f64>::zeros(hints.len(), locations.len());
    let mut bx = DVector::<f64>::zeros(hints.len());
    let mut by = DVector::<f64>::zeros(hints.len());

    for (i, (loc, hint)) in hints.iter().enumerate() {
        let idx = (i, *locations.get(loc).unwrap());
        match hint {
            Hint::At((x, y)) => {
                m[idx] = 1.0;
                bx[i] = *x as f64;
                by[i] = *y as f64;
            }
            Hint::From(other, (dx, dy)) => {
                m[idx] = 1.0;
                m[(i, *locations.get(other).unwrap())] = -1.0;
                bx[i] = *dx as f64;
                by[i] = *dy as f64;
            }
            Hint::Between(a, b) => {
                m[idx] = 2.0;
                m[(i, *locations.get(a).unwrap())] = -1.0;
                m[(i, *locations.get(b).unwrap())] = -1.0;
            }
        }
    }

    (m, bx, by, locations)
}

#[cfg(test)]
mod test {
    use std::fs::read_to_string;

    use super::*;

    #[test]
    fn p1() {
        let input = read_to_string(format!("examples/day07.txt")).unwrap();
        assert_eq!(solve(&input).0, "10185,13797");
    }
}
