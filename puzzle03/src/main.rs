use std::{collections::HashSet, fs};

fn main() {
    let input = fs::read_to_string("input.txt").expect("input file should be present");

    let result_part_one = part_one(&input);
    let result_part_two = part_two(&input);

    println!("Part One: {result_part_one}");
    println!("Part Two: {result_part_two}");
}

#[derive(Debug, PartialEq, Eq, Copy, Clone, Hash)]
struct Coordinate {
    row: i32,
    col: i32,
}

/*
 *  Obviously not the most performant solution with the pair generation and hashset but a fun one and easy to
 *  reuse.
 */

fn part_one(input: &str) -> i32 {
    let trees: Vec<Coordinate> = input
        .trim()
        .lines()
        .enumerate()
        .flat_map(|(row, line)| {
            line.chars()
                .enumerate()
                .filter_map(move |(col, pos_value)| match pos_value {
                    '#' => Some(Coordinate {
                        row: row as i32,
                        col: col as i32,
                    }),
                    _ => None,
                })
        })
        .collect();

    let lookup: HashSet<Coordinate> = HashSet::from_iter(trees.iter().copied());

    let mut squares = 0;
    for (i, &a) in trees.iter().enumerate() {
        for &b in trees.iter().skip(i + 1) {
            if a.row >= b.row || a.col > b.col {
                continue;
            }

            let row_diff = b.row - a.row;
            let col_diff = b.col - a.col;

            if row_diff != col_diff {
                continue;
            }

            let expected_point_1 = Coordinate {
                row: a.row,
                col: b.col,
            };
            let expected_point_2 = Coordinate {
                row: b.row,
                col: a.col,
            };

            if lookup.contains(&expected_point_1) && lookup.contains(&expected_point_2) {
                squares += 1;
            }
        }
    }

    squares
}

fn part_two(input: &str) -> i32 {
    let trees: Vec<Coordinate> = input
        .trim()
        .lines()
        .enumerate()
        .flat_map(|(row, line)| {
            line.chars()
                .enumerate()
                .filter_map(move |(col, pos_value)| match pos_value {
                    '#' => Some(Coordinate {
                        row: row as i32,
                        col: col as i32,
                    }),
                    _ => None,
                })
        })
        .collect();

    let lookup: HashSet<Coordinate> = HashSet::from_iter(trees.iter().copied());

    let mut rotated_squares = 0;
    for (i, &a) in trees.iter().enumerate() {
        for &b in trees.iter().skip(i + 1) {
            let perp_row = -(b.col - a.col);
            let perp_col = b.row - a.row;

            let shifted_a = Coordinate {
                row: a.row + perp_row,
                col: a.col + perp_col,
            };

            let shifted_b = Coordinate {
                row: b.row + perp_row,
                col: b.col + perp_col,
            };

            if lookup.contains(&shifted_a) && lookup.contains(&shifted_b) {
                rotated_squares += 1;
            }

            let opposite_a = Coordinate {
                row: a.row - perp_row,
                col: a.col - perp_col,
            };

            let opposite_b = Coordinate {
                row: b.row - perp_row,
                col: b.col - perp_col,
            };

            if lookup.contains(&opposite_a) && lookup.contains(&opposite_b) {
                rotated_squares += 1
            }
        }
    }
    rotated_squares / 4
}

#[cfg(test)]
mod tests {
    use crate::{part_one, part_two};

    #[test]
    fn test_part_one() {
        // Examples
        assert_eq!(
            part_one(
                "#...#
.....
.....
.....
#...#"
            ),
            1
        );
        assert_eq!(
            part_one(
                ".#..#
.....
.....
.#..#
....."
            ),
            1
        );
        assert_eq!(
            part_one(
                ".....
.....
.##..
.##..
....."
            ),
            1
        );
        assert_eq!(
            part_one(
                "#.###
.##.#
##.##
.#.#.
.##.#"
            ),
            1
        );

        assert_eq!(
            part_one(
                "#..#
.##.
.##.
#..#"
            ),
            2
        );
        assert_eq!(
            part_one(
                "#...#
.....
..#.#
.....
#.#.#"
            ),
            2
        );
        assert_eq!(
            part_one(
                "#...#..
.......
..#...#
.......
#...#..
.......
..#...#"
            ),
            2
        );
        assert_eq!(
            part_one(
                ".##..
.##.#
.....
#.##.
..##."
            ),
            2
        );

        assert_eq!(
            part_one(
                "#.#.#
.....
#.#.#
.....
#.#.#"
            ),
            5
        );

        assert_eq!(
            part_one(
                "#####
#####
#####
#####
#####"
            ),
            30
        );

        // Real Input & Expected Result
        assert_eq!(part_one(include_str!("input.txt")), 318);
    }

    #[test]
    fn test_part_two() {
        // Examples
        assert_eq!(
            part_two(
                "#...#
.....
.....
.....
#...#"
            ),
            1
        );
        assert_eq!(
            part_two(
                ".#...
....#
.....
#....
...#."
            ),
            1
        );
        assert_eq!(
            part_two(
                "..#..
.....
#...#
.....
..#.."
            ),
            1
        );
        assert_eq!(
            part_two(
                "....#..
.......
#......
.......
......#
.......
..#...."
            ),
            1
        );

        assert_eq!(
            part_two(
                "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
            ),
            6
        );
        assert_eq!(
            part_two(
                "..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
            ),
            6
        );
        assert_eq!(
            part_two(
                "#.###
.##.#
##.##
.#.#.
.##.#"
            ),
            5
        );
        assert_eq!(
            part_two(
                "#######
#######
#######
#######
#######
#######
#######"
            ),
            196
        );

        // Real Input & Expected Result
        assert_eq!(part_two(include_str!("input.txt")), 1284);
    }
}
