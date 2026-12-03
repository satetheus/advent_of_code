use itertools::Itertools;
use std::collections::HashMap;
use utils::process_file;

fn main() {
    if let Some(input) = process_file("2026", "3") {
        let map = input
            .iter()
            .map(|n| n.chars().collect::<Vec<char>>())
            .collect::<Vec<_>>();

        let solution_1 = count_squares(&get_trees(&map));
        println!("{solution_1}");

        println!("{}", count_rotated_trees(&map));
    }
}

fn get_trees(map: &[Vec<char>]) -> HashMap<usize, Vec<usize>> {
    let mut trees: HashMap<usize, Vec<usize>> = HashMap::with_capacity(map.len());

    for (line_count, line) in map.iter().enumerate() {
        let new_trees = line
            .iter()
            .enumerate()
            .filter_map(|(index, n)| (*n == '#').then_some(index));
        for tree_location in new_trees {
            trees
                .entry(line_count)
                .and_modify(|n| n.push(tree_location))
                .or_insert_with(|| vec![tree_location]);
        }
    }

    trees
}

fn count_squares(input: &HashMap<usize, Vec<usize>>) -> i32 {
    let mut total: i32 = 0;

    for line in input.keys() {
        for trees in input
            .get(line)
            .unwrap_or(&Vec::new())
            .iter()
            .combinations(2)
        {
            let tree1 = trees.first().unwrap_or(&&usize::MAX);
            let tree2 = trees.get(1).unwrap_or(&&usize::MAX);
            let dist = tree2.saturating_sub(**tree1);

            if !input.contains_key(&(line.saturating_add(dist))) {
                continue;
            }

            let more_trees = input.get(&(line.saturating_add(dist)));

            if let Some(bottom) = more_trees
                && bottom.contains(tree1)
                && bottom.contains(tree2)
            {
                total = total.saturating_add(1);
            }
        }
    }

    total
}

fn count_rotated_trees(input: &[Vec<char>]) -> i32 {
    let mut total: i32 = 0;
    let mut trees = Vec::new();

    for (y, line) in input.iter().enumerate() {
        for (x, space) in line.iter().enumerate() {
            if *space == '#' {
                trees.push([y.cast_signed(), x.cast_signed()]);
            }
        }
    }

    for (i, point) in trees.iter().enumerate() {
        for index in i.saturating_add(1)..trees.len() {
            let point2 = trees.get(index).unwrap_or(&[isize::MAX,isize::MAX]);
            let dists = (
                point2[0].saturating_sub(point[0]),
                point2[1].saturating_sub(point[1]),
            );
            let new_point1 = &[
                point[0].saturating_sub(dists.1),
                point[1].saturating_add(dists.0),
            ];
            let new_point2 = &[
                point2[0].saturating_sub(dists.1),
                point2[1].saturating_add(dists.0),
            ];

            if trees.contains(new_point1) && trees.contains(new_point2) {
                total = total.saturating_add(1);
            }
        }
    }

    total / 2
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_get_trees() {
        let input = vec![
            vec!['#', '.', '.', '.', '#'],
            vec!['.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.'],
            vec!['#', '.', '.', '.', '#'],
        ];
        let map = HashMap::from([(0_usize, vec![0, 4]), (4, vec![0, 4])]);
        assert_eq!(get_trees(&input), map);
    }

    #[test]
    fn test_count_squares() {
        let input = HashMap::from([(0_usize, vec![0, 4]), (4, vec![0, 4])]);
        assert_eq!(count_squares(&input), 1);
    }

    #[test]
    fn test_get_trees_plus_count_squares() {
        let input = vec![
            vec!['#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#'],
        ];
        assert_eq!(count_squares(&get_trees(&input)), 30);
        let input2 = vec![
            vec!['#', '.', '#', '#', '#'],
            vec!['.', '#', '#', '.', '#'],
            vec!['#', '#', '.', '#', '#'],
            vec!['.', '#', '.', '#', '.'],
            vec!['.', '#', '#', '.', '#'],
        ];
        assert_eq!(count_squares(&get_trees(&input2)), 1);
    }

    #[test]
    fn test_count_rotated_trees() {
        let input = vec![
            vec!['#', '.', '#', '#', '#'],
            vec!['.', '#', '#', '.', '#'],
            vec!['#', '#', '.', '#', '#'],
            vec!['.', '#', '.', '#', '.'],
            vec!['.', '#', '#', '.', '#'],
        ];
        assert_eq!(count_rotated_trees(&input), 5);

        let input2 = vec![
            vec!['#', '#', '#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#', '#', '#'],
        ];
        assert_eq!(count_rotated_trees(&input2), 196);

        let input3 = vec![
            vec!['#', '.', '.', '#', '.', '.', '#'],
            vec!['.', '.', '.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.', '.', '.'],
            vec!['#', '.', '.', '#', '.', '.', '#'],
            vec!['.', '.', '.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.', '.', '.'],
            vec!['#', '.', '.', '#', '.', '.', '#'],
        ];
        assert_eq!(count_rotated_trees(&input3), 6);

        let input4 = vec![
            vec!['.', '.', '#', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '#', '.', '.'],
            vec!['.', '#', '.', '.', '.', '.', '#'],
            vec!['.', '.', '.', '#', '.', '.', '.'],
            vec!['#', '.', '.', '.', '.', '#', '.'],
            vec!['.', '.', '#', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '#', '.', '.'],
        ];
        assert_eq!(count_rotated_trees(&input4), 6);
    }
}
