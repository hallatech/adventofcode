use std::fs;
use std::error::Error;
use std::collections::HashMap;

const INPUT_DIR: &str = "input";

fn main() -> Result<(), Box<dyn Error>> {
    println!("Day 3: Perfectly Spherical Houses in a Vacuum");

    let input = fs::read_to_string(format!("{}/d3.txt", INPUT_DIR).as_str())?;

    let total = run1(&input);
    println!("Part 1 total: {}", total);

    let total = run2(&input);
    println!("Part 2 total: {:?}", total);

    Ok(())
}

fn run1(input: &str) -> usize {
    let mut x = 0;
    let mut y = 0;
    let mut houses: HashMap<(i32,i32), u32> = HashMap::new();
    houses.insert((x,y),1); //santa delivers at the starting house

    for direction in input.chars() {
        match direction {
            '^' => y += 1,
            'v' => y -= 1,
            '>' => x += 1,
            '<' => x -= 1,
            _ => ()
        };
        houses.entry((x,y)).and_modify(|counter| *counter += 1).or_insert(1);
    }
    houses.len()
}

fn run2(input: &str) -> usize {
    let mut sx = 0;
    let mut sy = 0;
    let mut santas_houses: HashMap<(i32,i32), u32> = HashMap::new();
    santas_houses.insert((sx,sy),1); //santa delivers at the starting house

    let mut rx = 0;
    let mut ry = 0;
    let mut robo_santas_houses: HashMap<(i32,i32), u32> = HashMap::new();    
    robo_santas_houses.insert((rx,ry),1); //santa delivers at the starting house

    println!("santas_houses(1) : {:?}", santas_houses.len());
    println!("robo_santas_houses(1) : {:?}", robo_santas_houses.len());

    let mut santas_turn = true;
    for direction in input.chars() {
        match direction {
            '^' => { 
                if santas_turn {
                    sy += 1;
                } else {
                    ry += 1;
                }
            }
            'v' => {
                if santas_turn {
                    sy -= 1;
                } else {
                    ry -= 1;
                }
            }
            '>' => {
                if santas_turn {
                    sx += 1;
                } else {
                    rx += 1;
                }
                
            }
            '<' => {
                if santas_turn {
                    sx -= 1;
                } else {
                    rx -= 1;
                }
            } 
            _ => ()
        };
        if santas_turn {
            santas_houses.entry((sx,sy)).and_modify(|counter| *counter += 1).or_insert(1);
            santas_turn = false;
            println!("santas_houses(2) : {:?}", santas_houses.len());
        } else {
            robo_santas_houses.entry((rx,ry)).and_modify(|counter| *counter += 1).or_insert(1);
            santas_turn = true;
            println!("robo_santas_houses(2) : {:?}", robo_santas_houses.len());
        }
    }
    println!("santas_houses(3) : {:?}", santas_houses.len());
    println!("robo_santas_houses(3) : {:?}", robo_santas_houses.len());
    //merge the maps

    for (key, value) in robo_santas_houses {
        *santas_houses.entry(key).or_insert(0) += value;
    }
    santas_houses.len()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1a() {
        assert_eq!(run1(">"), 2);
    }

    #[test]
    fn test_1b() {
        assert_eq!(run1("^>v<"), 4);
    }

    #[test]
    fn test_1c() {
        assert_eq!(run1("^v^v^v^v^v"), 2);
    }

    #[test]
    fn test_2a() {
        assert_eq!(run2("^v"), 3);
    }

    #[test]
    fn test_2b() {
        assert_eq!(run2("^>v<"), 3);
    }

    #[test]
    fn test_2c() {
        assert_eq!(run2("^v^v^v^v^v"), 11);
    }

}