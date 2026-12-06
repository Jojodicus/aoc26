use std::collections::{HashMap, HashSet};

pub fn solve(input: &str) -> (usize, String) {
    let neighs = adj(input);
    let givens = HashMap::from([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]);
    (part1(&neighs), part2(&neighs, &givens, 2026))
}

fn adj(input: &str) -> HashMap<usize, HashSet<usize>> {
    let mut map = HashMap::new();

    for line in input.lines() {
        let mut split = line.split("-");

        let left: usize = split.next().unwrap().parse().unwrap();
        let neighs = split.next().unwrap().split(",");

        for neigh in neighs {
            let right: usize = neigh.parse().unwrap();
            {
                let left_set = map.entry(left).or_insert(HashSet::new());
                left_set.insert(right);
            } // had to do here since otherwise can't mut borrow for a second time
            map.entry(right).or_insert(HashSet::new()).insert(left);
        }
    }

    map
}

fn part1(adj: &HashMap<usize, HashSet<usize>>) -> usize {
    let mut filtered: HashSet<usize> = HashSet::new();

    // peel
    loop {
        let halo: Vec<usize> = adj
            .iter()
            .filter(|x| {
                let neighs = x.1;
                let neighs_filtered = neighs.iter().filter(|y| !filtered.contains(*y));
                !filtered.contains(x.0) && neighs_filtered.count() < 4
            })
            .map(|x| *x.0)
            .collect();

        if halo.len() == 1 {
            return halo[0];
        }

        filtered.extend(halo);
    }
}

fn distance(adj: &HashMap<usize, HashSet<usize>>, start: usize) -> HashMap<usize, isize> {
    let mut seen = HashMap::from([(start, 0)]);
    let mut work = std::collections::VecDeque::from([start]);
    while !work.is_empty() {
        let curr = work.pop_back().unwrap();
        let dis = *seen.get(&curr).unwrap();

        for neigh in adj.get(&curr).unwrap() {
            if seen.contains_key(neigh) {
                continue;
            }

            seen.insert(*neigh, dis + 1);
            work.push_front(*neigh);
        }
    }
    seen
}

fn part2(
    adj: &HashMap<usize, HashSet<usize>>,
    coords: &HashMap<usize, (isize, isize)>,
    search: usize,
) -> String {
    // find two adjacent corners
    let corners: Vec<usize> = adj
        .iter()
        .filter(|x| x.1.len() == 2)
        .map(|x| *x.0)
        .collect();
    let a = corners[0]; // (0, 0) relative
    let dis_a = distance(adj, a);
    let mut b = corners[1];
    let mut n = *dis_a.get(&b).unwrap();
    // corners[1] might have been the opposite corner
    if *dis_a.get(&corners[2]).unwrap() < n {
        b = corners[2];
        n /= 2;
    }
    let dis_b = distance(adj, b);

    let relative_coords = |x| {
        let da = dis_a.get(&x).unwrap();
        let db = dis_b.get(&x).unwrap();
        // da = r + c
        // db = r + (n - c)
        // +---
        // da + db = r + c + r + n - c = 2r + n
        // (da + db - n) / 2 = r
        let r = (da + db - n) / 2;
        (r, da - r)
    };

    let rel: Vec<(isize, isize)> = coords
        .iter()
        .map(|(&num, _)| relative_coords(num))
        .collect();
    let rel_search = relative_coords(search);

    // try all flips and rotates
    for swap in [false, true] {
        for sr in [-1, 1] {
            for sc in [-1, 1] {
                let rel2del = |(r, c)| {
                    if swap {
                        (sc * c, sr * r)
                    } else {
                        (sr * r, sc * c)
                    }
                };

                // new delta of each known grid-coord
                let del = rel.iter().map(|x| rel2del(*x));
                let del_search = rel2del(rel_search);

                // combo of real coords to grid coord candidates
                let mut zipped = coords.iter().zip(del);

                // use first one to try
                let probe = zipped.next().unwrap();
                let glob_del = (probe.0.1.0 - probe.1.0, probe.0.1.1 - probe.1.1);
                // everything else should match
                if zipped.all(|((_, &coord), (del_r, del_c))| {
                    (del_r + glob_del.0, del_c + glob_del.1) == coord
                }) {
                    return format!(
                        "{},{}",
                        del_search.0 + glob_del.0,
                        del_search.1 + glob_del.1
                    );
                }
            }
        }
    }
    unreachable!();
}

#[cfg(test)]
mod test {
    use std::fs::read_to_string;

    use super::*;

    #[test]
    fn p1() {
        let neigh = adj(&read_to_string(format!("examples/day06.txt")).unwrap());
        assert_eq!(part1(&neigh), 6);
    }

    #[test]
    fn p2() {
        let neigh = adj(&read_to_string(format!("examples/day06.txt")).unwrap());
        assert_eq!(
            part2(
                &neigh,
                &HashMap::from([(1, (11, 20)), (2, (10, 22)), (3, (12, 20))]),
                7
            ),
            "12,22"
        );
    }
}
