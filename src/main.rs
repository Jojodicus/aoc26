use std::{env::args, fs::read_to_string};

mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;

fn main() {
    let mut arguments = args();
    let program = arguments.next().unwrap();
    let day: u8 = arguments
        .next()
        .unwrap_or_else(|| panic!("usage: {program} <day:int> [input:path]"))
        .parse()
        .unwrap();
    let path = arguments
        .next()
        .unwrap_or_else(|| format!("input/day{day:02}.txt"));
    let input = read_to_string(path).unwrap();

    let (p1, p2) = match day {
        1 => day01::solve(&input),
        2 => day02::solve(&input),
        3 => day03::solve(&input),
        4 => day04::solve(&input),
        5 => day05::solve(&input),
        6 => {
            let (one, two) = day06::solve(&input);
            println!("part1: {one}\npart2: {two}");
            return;
        }
        7 => {
            let (one, two) = day07::solve(&input);
            println!("part1: {one}\npart2: {two}");
            return;
        }
        8 => {
            let (one, two) = day08::solve(&input);
            println!("part1: {one}\npart2: {two}");
            return;
        }
        _ => unimplemented!("day {day}!"),
    };

    println!("part1: {p1}\npart2: {p2}");
}
