mod day_one;
mod day_three;
mod day_two;
mod ingest;
use std::env;

fn main() {
    // Default day value
    let latest: u8 = 3;
    let day: u8 = env::args()
        .nth(1)
        .map_or(latest, |n| n.parse().unwrap_or(latest));
    match day {
        1 => day_one::solve(),
        2 => day_two::solve(),
        3 => day_three::solve(),
        _ => (),
    }
}
