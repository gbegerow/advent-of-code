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
fn update_window(window: &mut Window, grid: &[Vec<u32>]) {
    let width = grid.len();
    let height = grid[0].len();
    let mut buffer = vec![0u32; width * height];
    for x in 0..width {
        for y in 0..height {
            buffer[y * width + x] = grid[x][y];
        }
    }
    window.update_with_buffer(&buffer, width, height).unwrap();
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
pub fn aoc_2015_06_a(input: &str) -> usize {

    let buff_size = 1000;65
    #[cfg(feature = "viz")]
    let mut window = initialize_window(buff_size, buff_size);


    let mut grid = vec![vec![0u32; buff_size]; buff_size];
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
                for x in rect.x1..=rect.x2 {
                    for y in rect.y1..=rect.y2 {
                        grid[x][y] = LIGHT_ON_COLOR;
                    }
                }
            }
            Instruction::TurnOff(rect) => {
                for x in rect.x1..=rect.x2 {
                    for y in rect.y1..=rect.y2 {
                        grid[x][y] = LIGHT_OFF_COLOR;
                    }
                }
            }
            Instruction::Toggle(rect) => {
                for x in rect.x1..=rect.x2 {
                    for y in rect.y1..=rect.y2 {
                        if grid[x][y] == LIGHT_ON_COLOR {
                            grid[x][y] = LIGHT_OFF_COLOR;
                        } else {
                            grid[x][y] = LIGHT_ON_COLOR;
                        }
                    }
                }
            }
        }

        #[cfg(feature = "viz")]
        update_window(&mut window, &grid);
    }
    // count lights that are on
    grid.iter()
        .map(|row| row.iter().filter(|&&light| light == LIGHT_ON_COLOR).count())
        .sum()
}


const LIGHT_BRIGHTNESS_INCREMENT: u32 = 0x010101;
#[tracing::instrument]
pub fn aoc_2015_06_b(input: &str) -> usize {

    let buff_size = 1000;

    #[cfg(feature = "viz")]
    let mut window = initialize_window(buff_size, buff_size);


    let mut grid = vec![vec![0u32; buff_size]; buff_size];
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
                for x in rect.x1..=rect.x2 {
                    for y in rect.y1..=rect.y2 {
                        grid[x][y] += LIGHT_BRIGHTNESS_INCREMENT;
                    }
                }
            }
            Instruction::TurnOff(rect) => {
                for x in rect.x1..=rect.x2 {
                    for y in rect.y1..=rect.y2 {
                        grid[x][y] =grid[x][y].saturating_sub(LIGHT_BRIGHTNESS_INCREMENT);
                    }
                }
            }
            Instruction::Toggle(rect) => {
                for x in rect.x1..=rect.x2 {
                    for y in rect.y1..=rect.y2 {
                        grid[x][y] += LIGHT_BRIGHTNESS_INCREMENT * 2;
                    }
                }
            }
        }

        #[cfg(feature = "viz")]
        update_window(&mut window, &grid);
    }
    // count lights that are on
    grid.iter()
        .map(|row| row.iter().map(|&light| (light & 0xFF) as usize).sum::<usize>())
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
