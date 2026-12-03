use crate::ingest::file_to_string;
use std::cmp;
use std::error::Error;

pub fn solve() {
    println!("Solving Day 3 Part 1");
    let part_1_input = file_to_string(3, 1);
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

#[derive(PartialEq, Eq)]
enum Land {
    Tree,
    Ground,
}
fn char_to_land(c: char) -> Result<Land, Box<dyn Error>> {
    use Land::*;
    match c {
        '#' => Ok(Tree),
        '.' => Ok(Ground),
        _ => Err(Box::new(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "Unexpected character in input stream.",
        ))),
    }
}

fn part_1(input: &String) -> Result<usize, Box<dyn Error>> {
    let forest_or_err: Result<Vec<Vec<Land>>, Box<dyn Error>> = input
        .trim()
        .split_ascii_whitespace()
        .map(|row| {
            row.as_bytes()
                .iter()
                .map(|ch| char_to_land(*ch as char))
                .collect::<Result<Vec<Land>, Box<dyn Error>>>()
        })
        .collect();

    if let Err(e) = forest_or_err {
        return Err(e);
    }
    let forest = forest_or_err.unwrap();

    let mut squares: usize = 0;
    for row in 0..forest.len() - 1 {
        for col in 0..forest[0].len() - 1 {
            if forest[row][col] != Land::Tree {
                continue;
            }
            for side_len in 1..cmp::min(forest.len() - row, forest[0].len() - col) {
                if forest[row][col + side_len] == Land::Tree
                    && forest[row + side_len][col] == Land::Tree
                    && forest[row + side_len][col + side_len] == Land::Tree
                {
                    squares += 1;
                }
            }
        }
    }

    Ok(squares)
}

fn part_2(input: &String) -> Result<usize, Box<dyn Error>> {
    Ok(0)
}
