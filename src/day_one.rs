use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::io;
pub fn solve() {
    println!("Solving part 1");
    match part_1() {
        Ok(n) => println!("Answer: {n}"),
        Err(_) => println!("Error solving part 1"),
    }
    println!("Solving part 2");
    match part_2() {
        Ok(n) => println!("Answer: {n}"),
        Err(_) => println!("Error solving part 2"),
    }
}

fn part_1() -> Result<usize, Box<dyn Error>> {
    let input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input/1/1.txt"))?;
    let mut map: HashMap<usize, usize> = HashMap::new();

    for line in input.split_whitespace() {
        let num: usize = line.parse()?;
        *map.entry(num).or_insert(1) += 1;
    }

    let mut ids: [Option<usize>; 3] = [None; 3];
    let mut freqs: [Option<usize>; 3] = [None; 3];
    let mut lowest_f: usize = 0;
    let mut lowest_idx: usize = 0;

    for (id, f) in map {
        if f <= lowest_f {
            continue;
        }
        ids[lowest_idx] = Some(id);
        freqs[lowest_idx] = Some(f);

        let mut l_idx: usize = 0;
        let mut l_f: usize = freqs[0].unwrap();

        for i in 1..3 {
            match freqs[i] {
                Some(n) => {
                    if n < l_f {
                        l_idx = i;
                        l_f = n;
                    }
                }
                None => {
                    l_idx = i;
                    l_f = 0;
                    break;
                }
            }
        }
        lowest_idx = l_idx;
        lowest_f = l_f;
    }

    let mut ans: usize = 1;
    for n in ids {
        match n {
            Some(i) => ans *= i,
            None => {
                return Err(Box::new(io::Error::new(
                    io::ErrorKind::NotFound,
                    "3 different ids not found",
                )))
            }
        }
    }

    Ok(ans)
}

// Didn't expect part 2 to be so similar, otherwise would've made it more modular.
fn part_2() -> Result<usize, Box<dyn Error>> {
    let input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input/1/1.txt"))?;
    let mut map: HashMap<usize, usize> = HashMap::new();

    for line in input.split_whitespace() {
        let num: usize = line.parse()?;
        *map.entry(num).or_insert(1) += 1;
    }

    let mut ids: [Option<usize>; 3] = [None; 3];
    let mut freqs: [Option<usize>; 3] = [None; 3];
    let mut highest_f: usize = usize::MAX;
    let mut highest_idx: usize = 0;

    for (id, f) in map {
        if f >= highest_f {
            continue;
        }
        ids[highest_idx] = Some(id);
        freqs[highest_idx] = Some(f);

        let mut h_idx: usize = 0;
        let mut h_f: usize = freqs[0].unwrap();

        for i in 1..3 {
            match freqs[i] {
                Some(n) => {
                    if n > h_f {
                        h_idx = i;
                        h_f = n;
                    }
                }
                None => {
                    h_idx = i;
                    h_f = usize::MAX;
                    break;
                }
            }
        }
        highest_idx = h_idx;
        highest_f = h_f;
    }

    let mut ans: usize = 1;
    for n in ids {
        match n {
            Some(i) => ans *= i,
            None => {
                return Err(Box::new(io::Error::new(
                    io::ErrorKind::NotFound,
                    "3 different ids not found",
                )))
            }
        }
    }

    Ok(ans)
}
