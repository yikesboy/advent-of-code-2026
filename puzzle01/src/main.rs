use std::{collections::HashMap, fs};

fn main() {
    let input = fs::read_to_string("input.txt").expect("input file should be present");

    let result_part_one = part_one(&input);
    let result_part_two = part_two(&input);

    println!("Part One: {result_part_one}");
    println!("Part Two: {result_part_two}");
}

fn part_one(input: &str) -> i32 {
    let mut occurences = HashMap::new();

    input.lines().for_each(|id| {
        *occurences.entry(id).or_insert(0) += 1;
    });

    let mut counts: Vec<(&str, i32)> = occurences.into_iter().collect();
    counts.sort_unstable_by_key(|(_, elem)| *elem);

    counts
        .iter()
        .rev()
        .take(3)
        .map(|(id, _)| id.parse::<i32>().expect("ids should be integers"))
        .product()
}

fn part_two(input: &str) -> i32 {
    let mut occurences = HashMap::new();

    input.lines().for_each(|id| {
        *occurences.entry(id).or_insert(0) += 1;
    });

    let mut counts: Vec<(&str, i32)> = occurences.into_iter().collect();
    counts.sort_unstable_by_key(|(_, elem)| *elem);

    counts
        .iter()
        .take(3)
        .map(|(id, _)| id.parse::<i32>().expect("ids should be integers"))
        .product()
}

#[cfg(test)]
mod tests {
    use crate::{part_one, part_two};

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(include_str!("example_input.txt")), 186276);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(include_str!("example_input.txt")), 193050);
    }
}
