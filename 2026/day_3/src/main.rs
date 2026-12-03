use itertools::Itertools;
use std::collections::HashMap;
use utils::process_file;

fn main() {
    if let Some(input) = process_file("2026", "3") {
        let map = input
            .iter()
            .map(|n| n.chars().collect::<Vec<char>>())
            .collect::<Vec<_>>();

        let solution_1 = count_squares(&get_trees(map));
        println!("{solution_1}");
    }
}

fn get_trees(map: Vec<Vec<char>>) -> HashMap<usize, Vec<usize>> {
    let mut trees: HashMap<usize, Vec<usize>> = HashMap::with_capacity(map.len());

    for (line_count, line) in map.into_iter().enumerate() {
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
    let mut total = 0;

    for line in input.keys() {
        for trees in input
            .get(line)
            .unwrap_or(&Vec::new())
            .iter()
            .combinations(2)
        {
            let dist = trees[1] - trees[0];

            if !input.contains_key(&(line + dist)) {
                continue;
            }

            let more_trees = input.get(&(line + dist));

            if let Some(bottom) = more_trees
                && bottom.contains(trees[0])
                && bottom.contains(trees[1])
            {
                total += 1;
            }
        }
    }

    total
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
        assert_eq!(get_trees(input), map);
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
        assert_eq!(count_squares(&get_trees(input)), 30);
        let input2 = vec![
            vec!['#', '.', '#', '#', '#'],
            vec!['.', '#', '#', '.', '#'],
            vec!['#', '#', '.', '#', '#'],
            vec!['.', '#', '.', '#', '.'],
            vec!['.', '#', '#', '.', '#'],
        ];
        assert_eq!(count_squares(&get_trees(input2)), 1);
    }
}
