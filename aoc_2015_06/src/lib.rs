// #[allow(dead_code)]
/* Find the task under https://adventofcode.com/2015/day/06
    Solution idea:

*/
use regex::Regex;

struct Rectangle {
    x1: usize,
    y1: usize,
    x2: usize,
    y2: usize,
}

enum Instruction {
    TurnOn(Rectangle),
    TurnOff(Rectangle),
    Toggle(Rectangle),
}

#[cfg(feature = "viz")]
use minifb::{Window, WindowOptions};

#[cfg(feature = "viz")]
fn initialize_window(width: usize, height: usize) -> Window {
    let window_options = WindowOptions {
        resize: false,
        ..WindowOptions::default()
    };
    let mut window =
        Window::new("AoC 2015 06 Lights Grid Visualization", width, height, window_options).unwrap();
    window.set_target_fps(60);
    window
}

#[cfg(feature = "viz")]
fn update_window(window: &mut Window, grid: &[u32], width: usize, height: usize) {
    window.update_with_buffer(grid, width, height).unwrap();
}

fn parse_instructions(input: &str) -> Vec<Instruction> {
    // turn on 887,9 through 959,629
    let re =
        Regex::new(r"^\s*(turn on|turn off|toggle) (\d+),(\d+) through (\d+),(\d+)\s*$").unwrap();

    input
        .trim()
        .lines()
        .map(|l| {
            let caps = re.captures(l).unwrap();
            let x1 = caps.get(2).unwrap().as_str().parse::<usize>().unwrap();
            let y1 = caps.get(3).unwrap().as_str().parse::<usize>().unwrap();
            let x2 = caps.get(4).unwrap().as_str().parse::<usize>().unwrap();
            let y2 = caps.get(5).unwrap().as_str().parse::<usize>().unwrap();

            let rect = Rectangle { x1, y1, x2, y2 };

            match caps.get(1).unwrap().as_str() {
                "turn on" => Instruction::TurnOn(rect),
                "turn off" => Instruction::TurnOff(rect),
                "toggle" => Instruction::Toggle(rect),
                _ => panic!("unknown instruction"),
            }
        })
        .collect::<Vec<_>>()
}

const LIGHT_ON_COLOR: u32 = 0xFFFFFF; // White
const LIGHT_OFF_COLOR: u32 = 0x000000; // Black

#[tracing::instrument]
#[warn(clippy::needless_range_loop)] // explicit coords communicate intent better here
pub fn aoc_2015_06_a(input: &str) -> usize {

    let width = 1000;
    let height = 1000;
    #[cfg(feature = "viz")]
    let mut window = initialize_window(width, height);


    let mut grid = vec![0u32; width * height];
    let instructions = parse_instructions(input);

        // execute instructions
        // we might be able to optimize by combining overlapping rectangles 
        // into a list of non-overlapping rectangles with states
        // then we can just sum the areas of the "on" rectangles
        // but for now, we want to see the result as image
    for instr in instructions {
        // decide outside of loop which instruction to execute, even if it repeats code
        match instr {
            Instruction::TurnOn(rect) => {
                for y in rect.y1..=rect.y2 {
                    for x in rect.x1..=rect.x2 {
                        grid[y * width + x] = LIGHT_ON_COLOR;
                    }
                }
            }
            Instruction::TurnOff(rect) => {
                for y in rect.y1..=rect.y2 {
                    for x in rect.x1..=rect.x2 {
                        grid[y * width + x] = LIGHT_OFF_COLOR;
                    }
                }
            }
            Instruction::Toggle(rect) => {
                for y in rect.y1..=rect.y2 {
                    for x in rect.x1..=rect.x2 {
                        let idx = y * width + x;
                        if grid[idx] == LIGHT_ON_COLOR {
                            grid[idx] = LIGHT_OFF_COLOR;
                        } else {
                            grid[idx] = LIGHT_ON_COLOR;
                        }
                    }
                }
            }
        }

        #[cfg(feature = "viz")]
        update_window(&mut window, &grid, width, height);
    }
    // count lights that are on
    grid.iter()
        .filter(|&&light| light == LIGHT_ON_COLOR)
        .count()
}


const LIGHT_BRIGHTNESS_INCREMENT: u32 = 0x010101;
#[tracing::instrument]
#[warn(clippy::needless_range_loop)] // explicit coords communicate intent better here
pub fn aoc_2015_06_b(input: &str) -> usize {

    let width = 1000;
    let height = 1000;

    #[cfg(feature = "viz")]
    let mut window = initialize_window(width, height);


    let mut grid = vec![0u32; width * height];
    let instructions = parse_instructions(input);

        // execute instructions
        // we might be able to optimize by combining overlapping rectangles 
        // into a list of non-overlapping rectangles with states
        // then we can just sum the areas of the "on" rectangles
        // but for now, we want to see the result as image
    for instr in instructions {
        // decide outside of loop which instruction to execute, even if it repeats code
        // we might reach 0xFF let see what happens
        match instr {
            Instruction::TurnOn(rect) => {
                for y in rect.y1..=rect.y2 {
                    for x in rect.x1..=rect.x2 {
                        grid[y * width + x] += LIGHT_BRIGHTNESS_INCREMENT;
                    }
                }
            }
            Instruction::TurnOff(rect) => {
                for y in rect.y1..=rect.y2 {
                    for x in rect.x1..=rect.x2 {
                        grid[y * width + x] = grid[y * width + x].saturating_sub(LIGHT_BRIGHTNESS_INCREMENT);
                    }
                }
            }
            Instruction::Toggle(rect) => {
                for y in rect.y1..=rect.y2 {
                    for x in rect.x1..=rect.x2 {
                        grid[y * width + x] += LIGHT_BRIGHTNESS_INCREMENT * 2;
                    }
                }
            }
        }

        #[cfg(feature = "viz")]
        update_window(&mut window, &grid, width, height);
    }
    // count lights that are on
    grid.iter()
        .map(|&light| (light & 0xFF) as usize)
        .sum()
}

pub const INPUT: &str = include_str!("input.txt");

#[cfg(test)]
mod tests {

    #[test]
    fn aoc_2015_06_a() {
        assert_eq!(super::aoc_2015_06_a(super::INPUT), 377891);
    }

    #[test]
    fn aoc_2015_06_b() {
        assert_eq!(super::aoc_2015_06_b(super::INPUT), 14110788);
    }
}
