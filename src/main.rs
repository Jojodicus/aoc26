mod day01;

fn main() {
    let mut arguments = std::env::args();
    let program = arguments.next().unwrap();
    let day: u8 = arguments
        .next()
        .expect(&format!("usage: {program} <day:int> [input:path]"))
        .parse()
        .unwrap();
    let path = arguments.next().unwrap_or(format!("input/{day:02}.txt"));
    let input = std::fs::File::open(&path);

    match day {
        1 => day01::solve(input.unwrap()),
        _ => unimplemented!("day {day}!"),
    }
}
