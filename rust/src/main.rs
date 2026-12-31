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

#[derive(ValueEnum, Clone, Debug)]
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
                let input_file_path = "./events/2026/day-1/input.txt";
                let input = fs::read_to_string(input_file_path).unwrap();
                y2026::day1::solve(input);
            }
            _ => panic!("I've not done day {}", args.day),
        },
        _ => panic!("I've only done this in 2026."),
    }
}
