use clap::{Parser, ValueEnum};
use std::fs;

mod y2026;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    year: u16,
    day: u8,

    #[arg(short, long, value_enum, default_value_t = DayPart::Both)]
    part: DayPart,
}

#[derive(ValueEnum, Clone, Debug, PartialEq)]
enum DayPart {
    One,
    Two,
    Both,
}

fn main() {
    let args = Args::parse();

    let solve_part_1 = matches!(args.part, DayPart::One | DayPart::Both);
    let solve_part_2 = matches!(args.part, DayPart::Two | DayPart::Both);

    match (args.year, args.day) {
        (2026, 1) => {
            let input = get_input(args.year, args.day);
            let solution = y2026::day1::solve_both(&input);
            if solve_part_1 {
                println!("Part 1: {}", solution.0);
            }
            if solve_part_2 {
                println!("Part 2: {}", solution.1);
            }
        }
        (2026, 2) => {
            let input = get_input(args.year, args.day);
            if solve_part_1 {
                let solution = y2026::day2::solve_part_1(&input);
                let instructions = input.trim().chars().count();
                println!("{instructions} waypoints cover a distance of {solution}");
            }
            if solve_part_2 {
                let solution = y2026::day2::solve_part_2(&input);
                println!("The maximum possible distance the robot can cover is {solution}");
            }
        }
        (year, day) => panic!("I've not done day {day} in {year}"),
    }
}

fn get_input(year: u16, day: u8) -> String {
    fs::read_to_string(format!("./events/{year}/day-{day}/input.txt"))
        .unwrap_or_else(|e| panic!("No input for y{year}/d{day}: {e}"))
}
