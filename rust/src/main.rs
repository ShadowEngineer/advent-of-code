use clap::{Parser, ValueEnum};
use std::fs;

mod y2026;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    year: u16,
    day: u8,

    #[arg(short, long, value_enum, default_value_t = DayPart::All)]
    part: DayPart,
}

#[derive(ValueEnum, Clone, Debug, PartialEq)]
enum DayPart {
    One,
    Two,
    All,
}

fn main() {
    let args = Args::parse();
    match args.year {
        2026 => match args.day {
            1 => {
                let input = get_input(args.year, args.day);
                y2026::day1::solve(input);
            }
            2 => {
                let input = get_input(args.year, args.day);
                if args.part == DayPart::All || args.part == DayPart::One {
                    y2026::day2::solve_part_1(input.clone());
                }
                if args.part == DayPart::All || args.part == DayPart::Two {
                    y2026::day2::solve_part_2(input);
                }
            }
            _ => panic!("I've not done day {}", args.day),
        },
        _ => panic!("I've only done this in 2026."),
    }
}

fn get_input(year: u16, day: u8) -> String {
    fs::read_to_string(format!("./events/{year}/day-{day}/input.txt"))
        .expect(format!("No input for y{year}/d{day}").as_str())
}
