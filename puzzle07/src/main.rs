use std::{
    collections::{HashMap, VecDeque},
    fs,
};

use z3::{SatResult, Solver, ast::Real};

use crate::LocationDescription::{Between, Exact, Relative};

fn main() {
    let input = fs::read_to_string("input.txt").expect("input file should be present");

    let result_part_one = part_one(&input);
    let result_part_two = part_two(&input);

    println!("Part One: {},{}", result_part_one.0, result_part_one.1);
    println!("Part Two: {}, {}", result_part_two.0, result_part_two.1);
}

#[derive(Debug, Copy, Clone)]
struct Location {
    x: i32,
    y: i32,
}

#[derive(Debug, Copy, Clone)]
enum LocationDescription<'a> {
    Exact(Location),
    Relative(Location, &'a str),
    Between(&'a str, &'a str),
}

fn part_one(input: &str) -> (i32, i32) {
    const ITEM_OF_INTEREST: &str = "SHOVEL";
    let local_instructions: HashMap<&str, LocationDescription<'_>> = input
        .lines()
        .filter_map(|line| {
            let instruction_parts: Vec<_> = line.split_whitespace().collect();
            let location_name = instruction_parts.first().expect("should have key");
            match instruction_parts.get(2) {
                Some(string) if *string == "at" => {
                    let (x, y) = instruction_parts
                        .get(3)
                        .expect("should have atleast 4 elems")
                        .split_once(',')
                        .expect("should have x and y");
                    let x = x.parse::<i32>().expect("x should be i32 parseable");
                    let y = y.parse::<i32>().expect("y should be i32 parseable");
                    let location = Location { x, y };
                    let location_description = LocationDescription::Exact(location);

                    Some((*location_name, location_description))
                }
                Some(string) if string.contains(',') => {
                    let (x, y) = instruction_parts
                        .get(2)
                        .expect("should have atleast 3 elems")
                        .split_once(',')
                        .expect("should have x and y");
                    let x = x.parse::<i32>().expect("x should be i32 parseable");
                    let y = y.parse::<i32>().expect("y should be i32 parseable");
                    let from = instruction_parts.get(4).expect("should have 'from'");
                    let location = Location { x, y };

                    Some((*location_name, Relative(location, from)))
                }
                Some(string) if *string == "between" => {
                    let a = instruction_parts.get(3).expect("should have between a");
                    let b = instruction_parts.get(5).expect("should have between b");

                    Some((*location_name, Between(a, b)))
                }
                Some(_) | None => None,
            }
        })
        .collect();

    let mut pending = VecDeque::<&str>::new();
    let mut resolved = HashMap::<&str, Location>::new();
    pending.push_back(ITEM_OF_INTEREST);

    while let Some(location_name) = pending.pop_front() {
        if resolved.contains_key(location_name) {
            continue;
        }

        let location_description = local_instructions
            .get(location_name)
            .expect("should be present in instructions");

        match location_description {
            LocationDescription::Exact(location) => {
                resolved.insert(location_name, *location);
            }
            LocationDescription::Relative(location, from) => match resolved.get(from) {
                Some(from_location) => {
                    let new_location = Location {
                        x: location.x + from_location.x,
                        y: location.y + from_location.y,
                    };
                    resolved.insert(location_name, new_location);
                }
                None => {
                    pending.push_back(*from);
                    pending.push_back(location_name);
                }
            },
            LocationDescription::Between(a, b) => match (resolved.get(a), resolved.get(b)) {
                (Some(a), Some(b)) => {
                    let new_location = Location {
                        x: (a.x + b.x) / 2,
                        y: (a.y + b.y) / 2,
                    };
                    resolved.insert(location_name, new_location);
                }
                (Some(_), None) => {
                    pending.push_back(b);
                    pending.push_back(location_name);
                }
                (None, Some(_)) => {
                    pending.push_back(a);
                    pending.push_back(location_name);
                }
                (None, None) => {
                    pending.push_back(a);
                    pending.push_back(b);
                    pending.push_back(location_name);
                }
            },
        }

        if let Some(shove_location) = resolved.get(ITEM_OF_INTEREST) {
            return (shove_location.x, shove_location.y);
        }
    }

    panic!("no location resolved");
}

struct SymbolicLocation {
    x: Real,
    y: Real,
}

fn part_two(input: &str) -> (i32, i32) {
    const ITEM_OF_INTEREST: &str = "X";
    let solver = Solver::new();
    let variables: HashMap<&str, SymbolicLocation> = input
        .split_whitespace()
        .filter(|word| word.chars().all(|c| c.is_ascii_uppercase()))
        .map(|name| {
            (
                name,
                SymbolicLocation {
                    x: Real::new_const(format!("{name}_x")),
                    y: Real::new_const(format!("{name}_y")),
                },
            )
        })
        .collect();

    let instructions: Vec<(&str, LocationDescription<'_>)> = input
        .lines()
        .filter_map(|line| {
            let instruction: Vec<_> = line.split_whitespace().collect();
            let location_name = instruction.first().expect("should have key");
            match instruction.get(2) {
                Some(string) if *string == "at" => {
                    let (x, y) = instruction
                        .get(3)
                        .expect("should have atleast 4 elems")
                        .split_once(',')
                        .expect("should have x and y");
                    let x = x.parse::<i32>().expect("x should be i32 parseable");
                    let y = y.parse::<i32>().expect("y should be i32 parseable");
                    let location = Location { x, y };
                    let location_description = LocationDescription::Exact(location);

                    Some((*location_name, location_description))
                }
                Some(string) if string.contains(',') => {
                    let (x, y) = instruction
                        .get(2)
                        .expect("should have atleast 3 elems")
                        .split_once(',')
                        .expect("should have ','");
                    let x = x.parse::<i32>().expect("x should be i32 parseable");
                    let y = y.parse::<i32>().expect("y should be i32 parseable");
                    let from = instruction.get(4).expect("should have 'from'");
                    let location = Location { x, y };

                    Some((*location_name, Relative(location, from)))
                }
                Some(string) if *string == "between" => {
                    let a = instruction.get(3).expect("should have between a");
                    let b = instruction.get(5).expect("should have between b");

                    Some((*location_name, Between(a, b)))
                }
                Some(_) | None => None,
            }
        })
        .collect();

    for (location_name, location_description) in instructions {
        let name_sl = variables
            .get(location_name)
            .expect("should be present in variables");

        match location_description {
            Exact(location) => {
                solver.assert(name_sl.x.eq(Real::from_rational(location.x as i64, 1)));
                solver.assert(name_sl.y.eq(Real::from_rational(location.y as i64, 1)));
            }
            Relative(location, from) => {
                let from_sl = variables
                    .get(from)
                    .expect("from should be present in variables");

                solver.assert(
                    name_sl
                        .x
                        .eq(&from_sl.x + Real::from_rational(location.x as i64, 1)),
                );
                solver.assert(
                    name_sl
                        .y
                        .eq(&from_sl.y + Real::from_rational(location.y as i64, 1)),
                );
            }
            Between(a, b) => {
                let two = Real::from_rational(2, 1);
                let a_sl = variables.get(a).expect("a should be present");
                let b_sl = variables.get(b).expect("b should be present");
                solver.assert((&name_sl.x * &two).eq(&a_sl.x + &b_sl.x));
                solver.assert((&name_sl.y * &two).eq(&a_sl.y + &b_sl.y));
            }
        }
    }

    let target_sl = variables.get(ITEM_OF_INTEREST).expect("should be solvable");
    assert_eq!(solver.check(), SatResult::Sat);

    let model = solver.get_model().unwrap();
    let x = model.eval(&target_sl.x, true).unwrap();
    let y = model.eval(&target_sl.y, true).unwrap();

    let (num_x, dem_x) = x.as_rational().unwrap();
    let (num_y, dem_y) = y.as_rational().unwrap();

    assert_eq!(dem_x, 1);
    assert_eq!(dem_y, 1);

    (i32::try_from(num_x).unwrap(), i32::try_from(num_y).unwrap())
}

#[cfg(test)]
mod tests {
    use crate::{part_one, part_two};

    #[test]
    fn test_part_one() {
        // Examples
        assert_eq!(
            part_one(
                "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"
            ),
            (10185, 13797)
        );

        // Real Input & Expected Result
        assert_eq!(part_one(include_str!("input.txt")), (19350, 11895));
    }

    #[test]
    fn test_part_two() {
        // Examples
        //assert_eq!(part_two(""), 0);
        // Real Input & Expected Result
        assert_eq!(part_two(include_str!("input.txt")), (12949, 12233));
    }
}
