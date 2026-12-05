use std::{collections::HashSet, hash::Hash};

pub fn solve(input: &str) -> (usize, usize) {
    let buttons = process(input);
    (solve_part(1, &buttons), solve_part(2, &buttons))
}

fn solve_part(part: u8, buttons: &HashSet<Button>) -> usize {
    let mut states = HashSet::new();
    states.insert(0);

    for i in 0.. {
        // part1 stops at 3 iterations
        if part == 1 && i == 3 {
            break;
        }

        let mut new_states = HashSet::new();

        for &x in &states {
            for button in buttons {
                let press = button.press(x);

                // part1 unconditional, though always inserts by construction technically
                if part == 1 || press < 1_0000 {
                    new_states.insert(press);
                }
            }
        }

        match part {
            // we always have to press a button
            1 => states = new_states,
            // we can choose to stop
            2 => {
                let len_before = states.len();
                states.extend(new_states);
                // exhausted?
                if states.len() == len_before {
                    break;
                }
            },
            _ => unreachable!()
        }
    }

    states.iter().sum()
}


#[derive(Hash, PartialEq, Eq)]
enum Button {
    Append(usize),           // [A]
    Mul(usize),              // [*A]
    Div(usize),              // [/A]
    Replace(String, String), // [A->B]
    Oct,                     // [oct]
    Bksp,                    // [bksp]
}

impl Button {
    fn press(&self, x: usize) -> usize {
        match self {
            Button::Append(a) => x * 10 + a,
            Button::Mul(a) => x * a,
            Button::Div(a) => x / a,
            Button::Replace(a, b) => x.to_string().replace(a, b).parse().unwrap(),
            Button::Oct => format!("{:o}", x).parse().unwrap(),
            Button::Bksp => x / 10,
        }
    }
}

fn process(input: &str) -> HashSet<Button> {
    let mut set = HashSet::new();

    for button in input.split(" ") {
        if button == "[oct]" {
            set.insert(Button::Oct);
            continue;
        }
        if button == "[bksp]" {
            set.insert(Button::Bksp);
            continue;
        }
        if button.len() == 3 {
            let a = button.chars().nth(1).unwrap();
            set.insert(Button::Append(a.to_digit(10).unwrap() as usize));
            continue;
        }
        if button.len() == 6 {
            let a = button.chars().nth(1).unwrap();
            let b = button.chars().nth(4).unwrap();
            set.insert(Button::Replace(a.to_string(), b.to_string()));
            continue;
        }
        if button.chars().nth(1).unwrap() == '*' {
            let a = button.chars().nth(2).unwrap();
            set.insert(Button::Mul(a.to_digit(10).unwrap() as usize));
            continue;
        }
        if button.chars().nth(1).unwrap() == '/' {
            let a = button.chars().nth(2).unwrap();
            set.insert(Button::Div(a.to_digit(10).unwrap() as usize));
            continue;
        }
        unreachable!("no valid button");
    }

    set
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn p1() {
        assert_eq!(solve("[9] [*9] [/2] [1->9] [oct] [bksp]").0, 4268);
    }

    #[test]
    fn p2() {
        assert_eq!(solve("[9] [*9] [/2] [1->9] [oct] [bksp]").1, 35332647);
    }
}
