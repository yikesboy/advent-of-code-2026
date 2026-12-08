use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
};

const TARGET_ID: i32 = 2026;

fn main() {
    let input = fs::read_to_string("input.txt").expect("input file should be present");

    let result_part_one = part_one(&input);
    let result_part_two = part_two(&input, TARGET_ID, (47, 30), (29, 59), (56, 35));

    println!("Part One: {result_part_one}");
    println!("Part Two: ({}, {})", result_part_two.0, result_part_two.1);
}

fn nodes_at_depth(connections: &HashMap<i32, Vec<i32>>, source: i32, limit: i32) -> HashSet<i32> {
    let mut seen = HashSet::<i32>::new();
    let mut pending = VecDeque::<(i32, i32)>::new();
    let mut result = HashSet::<i32>::new();
    seen.insert(source);
    pending.push_back((source, 0));

    while let Some((current, depth)) = pending.pop_front() {
        if depth == limit {
            result.insert(current);
            continue;
        }

        for &node in connections.get(&current).expect("should hold current") {
            let is_new = seen.insert(node);
            if is_new {
                pending.push_back((node, depth + 1));
            }
        }
    }

    result
}

fn part_one(input: &str) -> i32 {
    let mut connections = HashMap::<i32, Vec<i32>>::new();

    for line in input.lines() {
        let (source, targets) = line.split_once('-').expect("each line should have a '-'");
        let source_id = source.parse::<i32>().expect("source should have i32 id");

        for target in targets.split(',') {
            let target_id = target.parse::<i32>().expect("target should have i32 id");
            connections.entry(source_id).or_default().push(target_id);
            connections.entry(target_id).or_default().push(source_id);
        }
    }

    let light_count = connections.keys().count();
    let corner_to_center_distance = (light_count.isqrt() - 1) as i32;

    let first_corner = connections
        .iter()
        .find(|(_, targets)| targets.len() == 2)
        .map(|(id, _)| id)
        .expect("should find first corner");

    let first_corner_candidates =
        nodes_at_depth(&connections, *first_corner, corner_to_center_distance);

    let second_corner = first_corner_candidates
        .iter()
        .find(|id| connections.get(*id).expect("should be present").len() == 2)
        .expect("should find second corner");

    let second_corner_candidates =
        nodes_at_depth(&connections, *second_corner, corner_to_center_distance);

    *first_corner_candidates
        .intersection(&second_corner_candidates)
        .next()
        .expect("should have an intersecting node")
}

fn node_distance_bfs(connections: &HashMap<i32, Vec<i32>>, source: i32) -> HashMap<i32, i32> {
    let mut pending = VecDeque::<(i32, i32)>::new();
    let mut distances = HashMap::<i32, i32>::new();
    pending.push_back((source, 0));
    distances.insert(source, 0);

    while let Some((current, depth)) = pending.pop_front() {
        for &node in connections
            .get(&current)
            .expect("current node should be in connection table")
        {
            if distances.contains_key(&node) {
                continue;
            }

            distances.insert(node, depth + 1);
            pending.push_back((node, depth + 1));
        }
    }

    distances
}

fn transform((x, y): (i32, i32), (swap, rx, ry): (bool, i32, i32)) -> (i32, i32) {
    let (x, y) = match swap {
        true => (y, x),
        false => (x, y),
    };
    (x * rx, y * ry)
}

fn place(
    coordinate: (i32, i32),
    transformation: (bool, i32, i32),
    (dx, dy): (i32, i32),
) -> (i32, i32) {
    let (x, y) = transform(coordinate, transformation);
    (x + dx, y + dy)
}

fn part_two(
    input: &str,
    target_id: i32,
    coordinate_one: (i32, i32),
    coordinate_two: (i32, i32),
    coordinate_three: (i32, i32),
) -> (i32, i32) {
    let mut connections = HashMap::<i32, Vec<i32>>::new();

    for line in input.lines() {
        let (source, targets) = line.split_once('-').expect("each line should have a '-'");
        let source_id = source.parse::<i32>().expect("source should have i32 id");

        for target in targets.split(',') {
            let target_id = target.parse::<i32>().expect("target should have i32 id");
            connections.entry(source_id).or_default().push(target_id);
            connections.entry(target_id).or_default().push(source_id);
        }
    }

    let light_count = connections.keys().count();
    let corner_to_center_distance = (light_count.isqrt() - 1) as i32;

    let first_corner = connections
        .iter()
        .find(|(_, targets)| targets.len() == 2)
        .map(|(id, _)| id)
        .expect("should find first corner");

    let first_corner_candidates =
        nodes_at_depth(&connections, *first_corner, corner_to_center_distance);

    let second_corner = first_corner_candidates
        .iter()
        .find(|id| connections.get(*id).expect("should be present").len() == 2)
        .expect("should find second corner");

    let first_corner_distances = node_distance_bfs(&connections, *first_corner);
    let second_corner_distances = node_distance_bfs(&connections, *second_corner);

    let coordinate_system: HashMap<i32, (i32, i32)> = first_corner_distances
        .iter()
        .map(|(&id, distance_a)| {
            let distance_b = *second_corner_distances
                .get(&id)
                .expect("should be present in second distance list");
            let x = (distance_a - distance_b + corner_to_center_distance) / 2;
            let y = (distance_a + distance_b - corner_to_center_distance) / 2;

            (id, (x, y))
        })
        .collect();

    let transformations = [
        (false, 1, 1),
        (false, -1, 1),
        (false, 1, -1),
        (false, -1, -1),
        (true, 1, 1),
        (true, -1, 1),
        (true, 1, -1),
        (true, -1, -1),
    ];

    let target_coordinates = [coordinate_one, coordinate_two, coordinate_three];
    let source_coordinates = [1, 2, 3].map(|id| {
        *coordinate_system
            .get(&id)
            .expect("coordinate values should be present")
    });

    let target_node_coords = coordinate_system
        .get(&target_id)
        .expect("target node should have coords");

    transformations
        .iter()
        .find_map(|&transformation| {
            let (new_x, new_y) = transform(source_coordinates[0], transformation);
            let offset = (
                target_coordinates[0].0 - new_x,
                target_coordinates[0].1 - new_y,
            );

            let second_coordinate_ok =
                place(source_coordinates[1], transformation, offset) == target_coordinates[1];
            let third_coordinate_ok =
                place(source_coordinates[2], transformation, offset) == target_coordinates[2];

            if second_coordinate_ok && third_coordinate_ok {
                Some(place(*target_node_coords, transformation, offset))
            } else {
                None
            }
        })
        .expect("should have one valid transformation")
}

#[cfg(test)]
mod tests {
    use crate::{TARGET_ID, part_one, part_two};

    #[test]
    fn test_part_one() {
        // Examples
        assert_eq!(
            part_one(
                "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"
            ),
            6
        );

        // Real Input & Expected Result
        assert_eq!(part_one(include_str!("input.txt")), 603);
    }

    #[test]
    fn test_part_two() {
        // Examples
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        assert_eq!(part_two(input, 7, (11, 20), (10, 22), (12, 20)), (12, 22));
        // Real Input & Expected Result
        assert_eq!(
            part_two(
                include_str!("input.txt"),
                TARGET_ID,
                (47, 30),
                (29, 59),
                (56, 35)
            ),
            (27, 45)
        );
    }
}
