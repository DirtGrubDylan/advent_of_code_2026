pub mod util;

mod day_01;
mod day_02;
mod day_03;
mod day_04;
mod day_05;
mod day_06;
mod day_07;
mod day_08;
mod day_09;
mod day_10;
mod day_11;
mod day_12;

use std::io::{self, Write};

fn print_seperator() {
    println!("-------------------------------------");
}

fn run_day(day: u32) {
    match day {
        1 => day_01::run(),
        2 => day_02::run(),
        3 => day_03::run(),
        4 => day_04::run(),
        5 => day_05::run(),
        6 => day_06::run(),
        7 => day_07::run(),
        8 => day_08::run(),
        9 => day_09::run(),
        10 => day_10::run(),
        11 => day_11::run(),
        12 => day_12::run(),
        _ => unimplemented!("I haven't done that day yet :("),
    }
}

/// Gets the user input.
///
/// # Panics
///
/// If line couldn't be flushed and/or stdin couldn't be read/parsed.
#[must_use]
pub fn get_user_input() -> u32 {
    let mut input_buffer = String::new();

    io::stdout().flush().expect("Could not flush stdout!");

    io::stdin()
        .read_line(&mut input_buffer)
        .expect("Failed to read user input!");

    input_buffer
        .trim()
        .parse::<u32>()
        .expect("Failed to parse user_input!")
}

fn main() {
    print_seperator();

    print!("Please choose a day to run (1-25): ");

    let input = get_user_input();

    print_seperator();

    run_day(input);

    print_seperator();
}
