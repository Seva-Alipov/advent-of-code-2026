use std::error::Error;
use std::fs;

// Get a string from a file in the predetermined file structure.
pub fn file_to_string(day: usize, part: usize) -> Result<String, Box<dyn Error>> {
    let file: String = fs::read_to_string(format!(
        "{}/input/{day}/{part}.txt",
        env!("CARGO_MANIFEST_DIR")
    ))?;

    Ok(file)
}
