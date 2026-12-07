use std::collections::{HashMap, HashSet};

pub fn solve(input: &str) -> (String, String) {
    let mut hints = process(input);
    let mut visited = HashSet::new();
    let part1 = get_location_of(&mut hints, &mut visited, "SHOVEL").unwrap();
    let part2 = get_location_of(&mut hints, &mut visited, "X");
    for hint in hints {
        println!("{}: {:?}", hint.0, hint.1);
    }
    (
        format!("{},{}", part1.0, part1.1), String::new(),
        // format!("{},{}", part2.0, part2.1),
    )
}

#[derive(Clone, Debug)]
enum Hint {
    At((isize, isize)),
    From(String, (isize, isize)),
    Between(String, String),
    Extra(String, String),
}

fn process(input: &str) -> HashMap<String, Vec<Hint>> {
    // TODO: to_string
    let mut hints = HashMap::new();

    let mut map_insert = |loc, hint| {
        hints.entry(loc).or_insert(vec![]).push(hint);
    };

    for line in input.lines() {
        let (location, instruction) = line.split_once(" is ").unwrap();

        let hint = if let Some(at) = instruction.strip_prefix("at ") {
            let (x, y) = at.split_once(",").unwrap();
            Hint::At((x.parse().unwrap(), y.parse().unwrap()))
        } else if let Some(between) = instruction.strip_prefix("between ") {
            let (a, b) = between.split_once(" and ").unwrap();
            map_insert(
                b.to_string(),
                Hint::Extra(a.to_string(), location.to_string()),
            );
            map_insert(
                a.to_string(),
                Hint::Extra(b.to_string(), location.to_string()),
            );
            Hint::Between(a.to_string(), b.to_string())
        } else {
            let (delta, other) = instruction.split_once(" from ").unwrap();
            let (s_dx, s_dy) = delta.split_once(",").unwrap();
            let (dx, dy): (isize, isize) = (s_dx.parse().unwrap(), s_dy.parse().unwrap());
            map_insert(
                other.to_string(),
                Hint::From(location.to_string(), (-dx, -dy)),
            );
            Hint::From(other.to_string(), (dx, dy))
        };

        map_insert(location.to_string(), hint);
    }
    hints
}

fn get_location_of(
    hints: &mut HashMap<String, Vec<Hint>>,
    visited: &mut HashSet<String>,
    location: &str,
) -> Option<(isize, isize)> {
    println!("--- {location} ---");
    if visited.contains(&location.to_string()) {
        println!("already there...");
        return None;
    }
    visited.insert(location.to_string());

    let loc_hints = hints.get(location).unwrap().clone(); // TODO: get rid of clone

    for hint in loc_hints {
        println!("{location} hint {:?}", hint);
        let res: Option<(isize, isize)> = match hint {
            Hint::At((x, y)) => Some((x, y)),
            Hint::From(other, (dx, dy)) => {
                let neigh = get_location_of(hints, visited, &other);
                if neigh == None {
                    None
                } else {
                    let mine = (neigh.unwrap().0 + dx, neigh.unwrap().1 + dy);
                    hints.insert(location.to_string(), vec![Hint::At(mine)]);
                    Some(mine)
                }
            }
            Hint::Between(a, b) => {
                let neigh1 = get_location_of(hints, visited, &a);
                if neigh1 == None {
                    None
                } else {
                    let neigh2 = get_location_of(hints, visited, &b);
                    if neigh2 == None {
                        None
                    } else {
                        let mine = (
                            (neigh1.unwrap().0 + neigh2.unwrap().0) / 2,
                            (neigh1.unwrap().1 + neigh2.unwrap().1) / 2,
                        );
                        hints.insert(location.to_string(), vec![Hint::At(mine)]);
                        Some(mine)
                    }
                }
            }
            Hint::Extra(start, pivot) => {
                let pos_start = get_location_of(hints, visited, &start);
                if pos_start == None {
                    None
                } else {
                    let pos_pivot = get_location_of(hints, visited, &pivot);
                    if pos_pivot == None {
                        None
                    } else {
                        let (dx, dy) = (
                            pos_pivot.unwrap().0 - pos_start.unwrap().0,
                            pos_pivot.unwrap().1 - pos_start.unwrap().1,
                        );
                        let mine = (pos_pivot.unwrap().0 + dx, pos_pivot.unwrap().1 + dy);
                        hints.insert(location.to_string(), vec![Hint::At(mine)]);
                        Some(mine)
                    }
                }
            }
        };

        if res != None {
            visited.remove(&location.to_string());
            println!("{location}: {:?}", res);
            return res;
        }
    }

    None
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
