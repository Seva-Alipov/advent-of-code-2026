use crate::ingest::file_to_string;
use std::cmp::Ordering;
use std::error::Error;
use std::io;

pub fn solve() {
    println!("Solving Day 2 Part 1");
    let part_1_input = file_to_string(2, 1);
    match part_1_input {
        Ok(s) => {
            match part_1(&s) {
                Ok(a) => println!("Answer: {a}"),
                Err(e) => _ = dbg!(e),
            };
            match part_2(&s) {
                Ok(a) => println!("Answer: {a}"),
                Err(e) => _ = dbg!(e),
            }
        }
        Err(_) => println!("Error ingesting input."),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

const fn colour_to_number(c: Colour) -> usize {
    use Colour::*;
    match c {
        Red => 0,
        Orange => 1,
        Yellow => 2,
        Green => 3,
        Blue => 4,
        Violet => 5,
    }
}

fn char_to_colour(c: char) -> Result<Colour, Box<dyn Error>> {
    use Colour::*;
    match c.to_ascii_lowercase() {
        'r' => Ok(Red),
        'o' => Ok(Orange),
        'y' => Ok(Yellow),
        'g' => Ok(Green),
        'b' => Ok(Blue),
        'v' => Ok(Violet),
        _ => Err(Box::new(io::Error::new(
            io::ErrorKind::NotFound,
            "Unexpected character which does not denote a colour",
        ))),
    }
}

fn distance_between_colours(origin: Colour, target: Colour) -> usize {
    let o = colour_to_number(origin);
    let t = colour_to_number(target);

    match t.cmp(&o) {
        Ordering::Greater => t - o,
        _ => t + 6 - o,
    }
}

fn part_1(input: &String) -> Result<usize, Box<dyn Error>> {
    let instructions_or_err: Result<Vec<Colour>, Box<dyn Error>> = input
        .trim()
        .as_bytes()
        .iter()
        .map(|c| char_to_colour(*c as char))
        .collect();

    if let Err(e) = instructions_or_err {
        return Err(e);
    }
    let instructions = instructions_or_err.unwrap();
    let mut distance: usize = 0;
    let mut current = Colour::Red;
    for c in instructions {
        distance += distance_between_colours(current, c);
        current = c;
    }
    Ok(distance)
}

fn part_2(input: &String) -> Result<usize, Box<dyn Error>> {
    let mut colour_amounts: [usize; 6] = [0; 6];

    for c in input.trim().as_bytes().iter() {
        colour_amounts[colour_to_number(char_to_colour(*c as char)?)] += 1;
    }

    // Start with the distance between the reds
    let mut distance: usize = colour_amounts[0] * 6;

    let mut last_seen_colour = 0;
    for i in (1..6).rev() {
        if colour_amounts[i] != 0 {
            colour_amounts[i] -= 1;
            distance += match i.cmp(&last_seen_colour) {
                Ordering::Greater => i - last_seen_colour,
                Ordering::Less => i + 6 - last_seen_colour,
                _ => panic!("Not supposed to see same colour twice here"),
            } + colour_amounts[i] * 6;

            last_seen_colour = i;
        }
    }

    Ok(distance)
}
