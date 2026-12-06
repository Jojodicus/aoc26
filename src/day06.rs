use std::collections::{HashMap, HashSet};

pub fn solve(input: &str) -> (usize, String) {
    let neighs = adj(input);
    (
        part1(&neighs),
        part2(&neighs, (47, 30), (29, 59), (56, 35), 2026),
    )
}

fn adj(input: &str) -> HashMap<usize, HashSet<usize>> {
    let mut map = HashMap::new();

    for line in input.lines() {
        // println!("{line}");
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

fn distance(adj: &HashMap<usize, HashSet<usize>>, start: usize, end: usize) -> isize {
    if start == end {
        return 0;
    }

    let mut seen = HashMap::from([(start, 0)]);
    let mut work = vec![start];
    loop {
        let curr = work.pop().unwrap();
        let dis = *seen.get(&curr).unwrap();

        for neigh in adj.get(&curr).unwrap() {
            if seen.contains_key(neigh) {
                continue;
            }

            if *neigh == end {
                return dis + 1;
            }

            seen.insert(*neigh, dis + 1);
            work.insert(0, *neigh);
        }
    }
}

fn relative_coords(
    adj: &HashMap<usize, HashSet<usize>>,
    a: usize,
    b: usize,
    n: isize,
    search: usize,
) -> (isize, isize) {
    let da = distance(adj, a, search);
    let db = distance(adj, b, search);
    // da = r + c
    // db = r + (n - c)
    // +---
    // da + db = r + c + r + n - c = 2r + n
    // (da + db - n) / 2 = r
    let r = (da + db - n) / 2;
    (r, da - r)
}

fn part2(
    adj: &HashMap<usize, HashSet<usize>>,
    coords1: (isize, isize),
    coords2: (isize, isize),
    coords3: (isize, isize),
    search: usize,
) -> String {
    let corners: Vec<usize> = adj
        .iter()
        .filter(|x| x.1.len() == 2)
        .map(|x| *x.0)
        .collect();
    let a = corners[0]; // (0, 0) relative
    let mut b = corners[1];
    let mut n = distance(adj, a, b);
    // corners[1] might have been the opposite corner
    if distance(adj, a, corners[2]) < n {
        b = corners[2];
        n /= 2;
    }

    let rel1 = relative_coords(adj, a, b, n, 1);
    let rel2 = relative_coords(adj, a, b, n, 2);
    let rel3 = relative_coords(adj, a, b, n, 3);
    let rel_search = relative_coords(adj, a, b, n, search);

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

                let del1 = rel2del(rel1);
                let del2 = rel2del(rel2);
                let del3 = rel2del(rel3);
                let del_search = rel2del(rel_search);

                let glob_del = (coords1.0 - del1.0, coords1.1 - del1.1);
                if (del2.0 + glob_del.0, del2.1 + glob_del.1) == coords2
                    && (del3.0 + glob_del.0, del3.1 + glob_del.1) == coords3
                {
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
        assert_eq!(distance(&neigh, 4, 7), 4);
        assert_eq!(part2(&neigh, (11, 20), (10, 22), (12, 20), 7), "12,22");
    }
}
