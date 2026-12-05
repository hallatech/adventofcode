use std::fs;
use std::error::Error;

const INPUT_DIR: &str = "input";

struct Present {
    length: u32,
    width: u32,
    height: u32,
}

impl Present {
    fn new(length: u32, width: u32, height: u32) -> Self {
        Present {
            length,
            width,
            height
        }
    }

    fn wrapping(&self) -> u32 {
        let mut sides = [self.length * self.width,  self.width * self.height, self.height * self.length];
        sides.sort();
        sides[0] + 2 * sides[0] + 2 * sides[1] + 2 * sides[2]
    }


    fn ribbon(&self) -> u32 {
        let mut sides = [self.length,  self.width, self.height];
        sides.sort();
        (sides[0] * 2) + (sides[1] * 2) + (self.height * self.width * self.length)
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("Day ay 2: I Was Told There Would Be No Math");

    let input = fs::read_to_string(format!("{}/d2.txt", INPUT_DIR).as_str())?;

    let total = run1(&input);
    println!("Part 1 total: {}", total);

    let total = run2(&input);
    println!("Part 2 total: {:?}", total);

    Ok(())
}

fn run1(input: &str) -> u32 {
    let mut total = 0;

    for line in input.lines() {
        let mut dimensions = line.split('x');
        let length = dimensions.next().unwrap().parse::<u32>().unwrap();
        let width = dimensions.next().unwrap().parse::<u32>().unwrap();
        let height = dimensions.next().unwrap().parse::<u32>().unwrap();

        // we don't need a struct but for fun we will add it
        let present = Present::new(
            length,
            width,
            height
        );

        total += present.wrapping();
    }
    total
}

fn run2(input: &str) -> u32 {
    let mut total = 0;

    for line in input.lines() {
        let mut dimensions = line.split('x');
        let length = dimensions.next().unwrap().parse::<u32>().unwrap();
        let width = dimensions.next().unwrap().parse::<u32>().unwrap();
        let height = dimensions.next().unwrap().parse::<u32>().unwrap();

        let present = Present::new(
            length,
            width,
            height
        );

        total += present.ribbon();
    }
    total
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        assert_eq!(run1("2x3x4"), 58);
    }

    #[test]
    fn test_2() {
        assert_eq!(run1("1x1x10"), 43);
    }

    #[test]
    fn test_3() {
        assert_eq!(run2("2x3x4"), 34);
    }

    #[test]
    fn test_4() {
        assert_eq!(run2("1x1x10"), 14);
    }

}