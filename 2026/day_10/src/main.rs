use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashSet};
use utils::{Matrix, ToCharVecExt, process_file};

fn main() {
    if let Some(input) = process_file("2026", "10") {
        let maps = input.into_iter().fold(Vec::new(), |mut acc, n| {
            if n.is_empty() || acc.is_empty() {
                acc.push(Vec::new());
            } else if let Some(item) = acc.last_mut() {
                item.push(n);
            }
            acc
        });

        let mut product_dist: i64 = 1;

        for raw_map in maps {
            let full_map = Matrix::from(raw_map.to_char_vec());
            let mut sub_dist = 0;

            for (robot, goal) in find_robots_and_goals(&full_map) {
                let map = full_map.sub_matrix(robot, goal);
                if let Some(dist) =
                    a_star_pathfind(&map, (0, 0), (goal.0 - robot.0, goal.1 - robot.1))
                {
                    sub_dist += dist.try_into().unwrap_or(0);
                } else {
                    println!("path not found");
                }
            }

            product_dist *= sub_dist;
        }

        println!("Part 1: {product_dist}");
    }
}

#[allow(clippy::indexing_slicing)]
fn find_robots_and_goals(input: &Matrix<char>) -> Vec<((usize, usize), (usize, usize))> {
    let mut robots = vec![];
    let mut goals = vec![];
    for y in 0..input.height {
        for x in 0..input.width {
            match input.get_item((x, y)) {
                Some('@') => {
                    robots.push((x, y));
                }
                Some('S') => {
                    goals.push((x, y));
                }
                _ => (),
            }
        }
    }

    assert!(robots.len() == goals.len());
    let mut combined = vec![];
    for i in 0..robots.len() {
        combined.push((robots[i], goals[i]));
    }

    combined
}

#[allow(unused)]
fn a_star_pathfind(
    input: &Matrix<char>,
    robot: (usize, usize),
    goal: (usize, usize),
) -> Option<usize> {
    let mut heap = BinaryHeap::new();
    let mut seen: HashSet<(usize, usize)> = HashSet::new();
    seen.insert(robot);
    heap.push(Priority::from((robot, goal, 0)));

    while let Some(Priority {
        cost,
        distance,
        position,
    }) = heap.pop()
    {
        if position == goal {
            return Some(distance);
        }

        for neighbor in input.get_neighbors(position) {
            if input.get_item(neighbor).unwrap_or(&'#') == &'#' || !seen.insert(neighbor) {
                continue;
            }

            heap.push(Priority::from((neighbor, goal, distance + 1)));
        }
    }

    None
}

#[derive(Copy, Clone, Eq, PartialEq)]
struct Priority {
    cost: usize,
    distance: usize,
    position: (usize, usize),
}

impl From<((usize, usize), (usize, usize), usize)> for Priority {
    fn from((location, goal, distance): ((usize, usize), (usize, usize), usize)) -> Self {
        Self {
            cost: goal
                .0
                .saturating_sub(location.0)
                .saturating_add(goal.1)
                .saturating_sub(location.1)
                .saturating_add(distance),
            distance,
            position: location,
        }
    }
}

// these impls come almost straight from:
// https://doc.rust-lang.org/std/collections/binary_heap/index.html
impl Ord for Priority {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .cmp(&self.cost)
            .then_with(|| self.position.cmp(&other.position))
    }
}

impl PartialOrd for Priority {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_r_and_g() {
        let map = Matrix {
            width: 7,
            height: 7,
            items: vec![
                '@', '.', '.', '#', '.', '.', '.', '.', '#', '.', '#', '.', '#', '.', '.', '#',
                '.', '.', '.', '#', '.', '.', '#', '#', '#', '#', '#', '.', '.', '#', '.', '.',
                '.', '.', '.', '.', '#', '.', '#', '#', '#', '.', '.', '#', '.', '#', '.', '.',
                'S',
            ],
        };

        assert_eq!(
            find_robots_and_goals(&map).first().unwrap(),
            &((0_usize, 0_usize), (6, 6))
        );
    }

    #[test]
    fn test_a_star_pathfind() {
        let input = vec![
            "###################".to_string(),
            "#@#...#@....#@....#".to_string(),
            "#.#.#.#.###.#.#####".to_string(),
            "#...#.#.#.#.#.#...#".to_string(),
            "#.#####.#.#.#.#.#.#".to_string(),
            "#....S#...#S#...#S#".to_string(),
            "###################".to_string(),
        ];
        let map = Matrix::from(input.to_char_vec());

        assert_eq!(
            a_star_pathfind(&map.sub_matrix((1, 1), (5, 5)), (0, 0), (4, 4)),
            Some(8)
        );
        assert_eq!(
            a_star_pathfind(&map.sub_matrix((7, 1), (11, 5)), (0, 0), (4, 4)),
            Some(8)
        );
        assert_eq!(
            a_star_pathfind(&map.sub_matrix((13, 1), (17, 5)), (0, 0), (4, 4)),
            Some(12)
        );
    }

    #[test]
    fn test_sub_matrix_util() {
        let input = Matrix::from(
            vec![
                "###################".to_string(),
                "#@#...#@....#@....#".to_string(),
                "#.#.#.#.###.#.#####".to_string(),
                "#...#.#.#.#.#.#...#".to_string(),
                "#.#####.#.#.#.#.#.#".to_string(),
                "#....S#...#S#...#S#".to_string(),
                "###################".to_string(),
            ]
            .to_char_vec(),
        );
        let expected1 = Matrix::from(
            vec![
                "@....".to_string(),
                ".####".to_string(),
                ".#...".to_string(),
                ".#.#.".to_string(),
                "...#S".to_string(),
            ]
            .to_char_vec(),
        );
        assert_eq!(input.sub_matrix((13, 1), (17, 5)), expected1);
    }

    #[test]
    fn test_combined() {
        let input = vec![
            "###################".to_string(),
            "#@#...#@....#@....#".to_string(),
            "#.#.#.#.###.#.#####".to_string(),
            "#...#.#.#.#.#.#...#".to_string(),
            "#.#####.#.#.#.#.#.#".to_string(),
            "#....S#...#S#...#S#".to_string(),
            "###################".to_string(),
            String::new(),
            "#########################".to_string(),
            "#@..#.#@....#@..#.#@....#".to_string(),
            "#.###.#.#####.#.#.#####.#".to_string(),
            "#.....#.#...#.#.#.#.#...#".to_string(),
            "#####.#.#.###.###.#.#.###".to_string(),
            "#....S#....S#....S#....S#".to_string(),
            "#########################".to_string(),
            String::new(),
            "#########################".to_string(),
            "#@..#...#@....#.#@......#".to_string(),
            "#.#.#.#.#.#####.#.#.#####".to_string(),
            "#.#...#.#.#.....#.#.....#".to_string(),
            "#.#######.#.###.#.#####.#".to_string(),
            "#...#...#.#...#.#.#...#.#".to_string(),
            "#.#.#.###.###.#.#.###.#.#".to_string(),
            "#.#....S#.....#S#...#..S#".to_string(),
            "#########################".to_string(),
        ];
        let maps = input.into_iter().fold(Vec::new(), |mut acc, n| {
            if n.is_empty() || acc.is_empty() {
                acc.push(Vec::new());
            } else if let Some(item) = acc.last_mut() {
                item.push(n);
            }
            acc
        });

        let mut product_dist: i32 = 1;

        for raw_map in maps {
            let full_map = Matrix::from(raw_map.to_char_vec());
            let mut sub_dist = 0;

            for (robot, goal) in find_robots_and_goals(&full_map) {
                let map = full_map.sub_matrix(robot, goal);
                if let Some(dist) =
                    a_star_pathfind(&map, (0, 0), (goal.0 - robot.0, goal.1 - robot.1))
                {
                    sub_dist += dist.try_into().unwrap_or(0);
                } else {
                    println!("path not found");
                }
            }

            product_dist *= sub_dist;
        }
        assert_eq!(product_dist, 48384);
    }
}
