use std::fs;

pub fn read_input(day: u8) -> String {
    let path = format!("inputs/{day:02}.txt");
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("couldn't read {path}: {e}"))
}