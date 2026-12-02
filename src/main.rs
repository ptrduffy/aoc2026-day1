use std::{env, fs};

use day1::*;

fn main() {
    let args: Vec<String> = env::args().collect();
    // dbg!(&args);

    let file_path = &args[1];    
    let contents = fs::read_to_string(file_path)
        .expect("Failed to read file.");

    println!("contents is at {:p}" , &contents);

    let ids = parse_input(&contents);

    println!("Parsed input is at {:p}" , &ids);

    let result = solve(ids);

    println!("Part 1 result is: {result}")

}
