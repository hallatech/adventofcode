use std::fs;
use std::process;
use std::error::Error;
use std::collections::HashMap;

const INPUT_DIR: &str = "input";

fn main() {
    println!("Day 1: Dusty Shed");

    // Run part 1 & 2
    if let Err(e) = run(format!("{}/d1a.txt", INPUT_DIR).as_str()) {
        eprintln!("Application error: {e}");
        process::exit(1);
    };
}

fn run(filepath: &str) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(filepath)?;

    let mut counts:HashMap<u32, u32> = HashMap::new();

    for line in contents.lines() {
        counts.entry(line.trim().parse().unwrap()).and_modify(|counter| *counter +=1).or_insert(1);
    }
    let mut sorted: Vec<_> = counts.iter().collect();
    sorted.sort_by_key(|a| a.1);

    let mut total = 1;
    for i in  sorted.len() - 3 .. sorted.len() {
        total *= sorted[i].0;
    }
    println!("Total highest 3: {}", total);

    let mut total = 1;
    for i in 0..=2 {
        total *= sorted[i].0;
    }
    println!("Total lowest 3 : {}", total);

    Ok(())
}