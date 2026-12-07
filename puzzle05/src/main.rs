use std::{
    collections::{HashSet, VecDeque},
    fs,
};

/*
*   Part One is a brute-force approach, because the search space is quote small with 9 instructions
*   in the input imo. => 10 Instructions ^ 3 = 1000 possible sequences.
*/

fn main() {
    let input = fs::read_to_string("input.txt").expect("input file should be present");

    let result_part_one = part_one(&input);
    let result_part_two = part_two(&input);

    println!("Part One: {result_part_one}");
    println!("Part Two: {result_part_two}");
}

#[derive(Debug, Copy, Clone)]
enum Instruction {
    Append(char),
    Multiply(i32),
    Divide(i32),
    Replace(char, char),
    Octal,
    Backspace,
    NoOp,
}

impl Instruction {
    fn apply(&self, value: i32) -> i32 {
        match self {
            Instruction::Append(appendee) => {
                if value == 0 {
                    return appendee.to_digit(10).expect("should be parsable to digit") as i32;
                } else {
                    let mut new = value.to_string();
                    new.push(*appendee);
                    new.parse::<i32>().expect("should be i32 parseable: '{}'")
                }
            }
            Instruction::Multiply(factor) => value * factor,
            Instruction::Divide(divisor) => value / divisor,
            Instruction::Replace(replacee, replacement) => value
                .to_string()
                .chars()
                .map(|char| {
                    if char == *replacee {
                        *replacement
                    } else {
                        char
                    }
                })
                .collect::<String>()
                .parse::<i32>()
                .expect("should be i32 parseable"),
            Instruction::Octal => {
                let octal = format!("{:o}", value);
                i32::from_str_radix(&octal, 10).expect("should be parseable back to i32")
            }
            Instruction::Backspace => value / 10,
            Instruction::NoOp => value,
        }
    }
}

fn part_one(input: &str) -> i32 {
    let mut instructions: Vec<Instruction> = input
        .split(" ")
        .filter_map(|instruction| {
            let first = instruction.chars().nth(1);
            let second = instruction.chars().nth(2);

            match (first, second) {
                (Some(first), Some(second)) if first.is_ascii_digit() => match second {
                    ']' => Some(Instruction::Append(first)),
                    '-' => {
                        let replacement = instruction
                            .chars()
                            .nth(4)
                            .expect("replacement should be present");
                        Some(Instruction::Replace(first, replacement))
                    }
                    _ => None,
                },
                (Some(first), Some(second)) => match first {
                    '*' => Some(Instruction::Multiply(
                        second.to_digit(10).expect("should be digit") as i32,
                    )),
                    '/' => Some(Instruction::Divide(
                        second.to_digit(10).expect("should be digit") as i32,
                    )),
                    'o' => Some(Instruction::Octal),
                    'b' => Some(Instruction::Backspace),
                    _ => None,
                },
                _ => None,
            }
        })
        .collect();
    instructions.push(Instruction::NoOp);

    let mut values: Vec<i32> = Vec::new();
    for a in &instructions {
        for b in &instructions {
            for c in &instructions {
                let current_instructions = vec![*a, *b, *c];
                let mut local_result = 0;
                for ci in current_instructions {
                    local_result = ci.apply(local_result);
                }
                values.push(local_result);
                //println!("[{:?}] [{:?}] [{:?}] -> {}", a, b, c, local_result);
            }
        }
    }

    values.sort_unstable();
    values.dedup();

    return values.iter().sum();
}

fn part_two(input: &str) -> i32 {
    let instructions: Vec<Instruction> = input
        .split(" ")
        .filter_map(|instruction| {
            let first = instruction.chars().nth(1);
            let second = instruction.chars().nth(2);

            match (first, second) {
                (Some(first), Some(second)) if first.is_ascii_digit() => match second {
                    ']' => Some(Instruction::Append(first)),
                    '-' => {
                        let replacement = instruction
                            .chars()
                            .nth(4)
                            .expect("replacement should be present");
                        Some(Instruction::Replace(first, replacement))
                    }
                    _ => None,
                },
                (Some(first), Some(second)) => match first {
                    '*' => Some(Instruction::Multiply(
                        second.to_digit(10).expect("should be digit") as i32,
                    )),
                    '/' => Some(Instruction::Divide(
                        second.to_digit(10).expect("should be digit") as i32,
                    )),
                    'o' => Some(Instruction::Octal),
                    'b' => Some(Instruction::Backspace),
                    _ => None,
                },
                _ => None,
            }
        })
        .collect();

    let mut discovered = HashSet::<i32>::new();
    let mut pending = VecDeque::<i32>::new();
    discovered.insert(0);
    pending.push_back(0);

    while let Some(current_number) = pending.pop_front() {
        for instruction in &instructions {
            let result = instruction.apply(current_number);
            if result < 10000 {
                let is_new = discovered.insert(result);

                if is_new {
                    pending.push_back(result);
                }
            }
        }
    }

    discovered.iter().sum()
}

#[cfg(test)]
mod tests {
    use crate::{part_one, part_two};

    #[test]
    fn test_part_one() {
        // Examples
        assert_eq!(part_one("[9] [*9] [/2] [1->9] [oct] [bksp]"), 4268);

        // Real Input & Expected Result
        assert_eq!(part_one(include_str!("input.txt")), 18957);
    }

    #[test]
    fn test_part_two() {
        // Examples
        assert_eq!(part_two("[9] [*9] [/2] [1->9] [oct] [bksp]"), 35332647);

        // Real Input & Expected Result
        assert_eq!(part_two(include_str!("input.txt")), 40767683);
    }
}
