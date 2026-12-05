use std::fs;
use std::error::Error;

const INPUT_DIR: &str = "input";

fn main() -> Result<(), Box<dyn Error>> {
    println!("Day 1: Not Quite Lisp");

    let input = fs::read_to_string(format!("{}/d1.txt", INPUT_DIR).as_str())?;
    let floor = walk(&input);
    println!("Part 1 total: {}", floor);

    let step = enter_basement(&input);
    println!("Part 2 total: {:?}", step.unwrap());

    Ok(())
}

fn walk(input: &str) -> i32 { //floor
    let mut floor = 0;
    for c in input.chars() {
        if c == '(' {
            floor += 1;
        } else {
            floor -= 1;
        }
    }
    floor
}

fn enter_basement(input: &str) -> Option<u32> { //character number entering basement -1
    let mut floor = 0;
    let mut step = 0;
    for c in input.chars() {
        step += 1;
        if c == '(' {
            floor += 1;
        } else {
            floor -= 1;
        }
        if floor == -1 {
            return Some(step)
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        assert_eq!(walk("(())"), 0);
        assert_eq!(walk("()()"), 0);
    }

    #[test]
    fn test_2() {
        assert_eq!(walk("((("), 3);
        assert_eq!(walk("(()(()("), 3);
        assert_eq!(walk("))((((("), 3);
    }

    #[test]
    fn test_3() {
        assert_eq!(walk("())"), -1);
        assert_eq!(walk("))("), -1);
        assert_eq!(walk(")))"), -3);
        assert_eq!(walk(")())())"), -3);
    }

    #[test]
    fn test_step() {
        assert_eq!(enter_basement(")"), Some(1));
        assert_eq!(enter_basement("()())"), Some(5));
    }
}