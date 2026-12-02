use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").expect("input file should be present");

    let result_part_one = part_one(&input);
    let result_part_two = part_two(&input);

    println!("Part One: {result_part_one}");
    println!("Part Two: {result_part_two}");
}

fn part_one(input: &str) -> i32 {
    let program: Vec<WaypointColor> = input
        .trim()
        .chars()
        .filter_map(|c| WaypointColor::try_from(c).ok())
        .collect();

    let mut current = WaypointColor::Red;

    program
        .iter()
        .map(|step| {
            let distance = current.distance_to(*step);
            current = *step;
            distance
        })
        .sum()
}

fn part_two(input: &str) -> i32 {
    let mut program: Vec<WaypointColor> = input
        .trim()
        .chars()
        .filter_map(|c| WaypointColor::try_from(c).ok())
        .collect();

    program.sort_by_key(|key| WaypointColor::Red.distance_to(*key));
    program.reverse();

    let mut current = WaypointColor::Red;

    program
        .iter()
        .map(|step| {
            let distance = current.distance_to(*step);
            current = *step;
            distance
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use crate::{part_one, part_two};

    #[test]
    fn test_part_one() {
        // Examples
        assert_eq!(part_one("obbvb"), 16);
        assert_eq!(part_one("vbgyor"), 30);
        assert_eq!(part_one("vvvvvv"), 35);
        assert_eq!(part_one("roygbv"), 11);

        // Real Input & Expected Result
        assert_eq!(part_one(include_str!("input.txt")), 3914);
    }

    #[test]
    fn test_part_two() {
        // Examples
        assert_eq!(part_two("rybryb"), 32);
        assert_eq!(part_two("vrvbvg"), 33);
        assert_eq!(part_two("groovyyoyo"), 55);
        assert_eq!(part_two("roygbvroygbvroygbv"), 103);

        // Real Input & Expected Result
        assert_eq!(part_two(include_str!("input.txt")), 6451);
    }
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
enum WaypointColor {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for WaypointColor {
    type Error = String;

    fn try_from(character: char) -> Result<Self, Self::Error> {
        match character {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            other => panic!("not supported: '{other}'"),
        }
    }
}

impl WaypointColor {
    fn distance_to(&self, need: Self) -> i32 {
        (need as i32 - *self as i32 - 1).rem_euclid(6) + 1
    }
}
