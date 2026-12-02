mod day_one;
mod day_two;
use std::env;

fn main() {
    println!("Hello, world!");
    // Default day value
    let latest: u8 = 1;
    let day: u8 = env::args()
        .nth(1)
        .map_or(latest, |n| n.parse().unwrap_or(latest));
    match day {
        1 => day_one::solve(),
        _ => (),
    }
}
