use std::collections::HashMap;
use utils::process_file;

fn main() {
    if let Some(input) = process_file("2026", "6") {
        let mut grid = make_grid(input);
        let corners = identify_corners(&grid);
        let max_id = update_dists(&mut grid, &corners);

        println!("corners: {corners:?}");
        println!("center: {max_id}");

        println!("{:?}", grid.keys().collect::<Vec<&i32>>().sort());
    }
}

fn make_grid(input: Vec<String>) -> HashMap<i32, (i32, Vec<i32>)> {
    let mut lights: HashMap<i32, (i32, Vec<i32>)> = HashMap::new();

    for line in input {
        //split string to id, vec<ids>
        let connection: Vec<String> = line
            .split('-')
            .map(|n| n.parse().unwrap_or(String::new()))
            .collect();
        let id1 = connection
            .first()
            .map_or(String::new(), ToString::to_string)
            .parse::<i32>()
            .unwrap_or(0);
        let other_ids: Vec<i32> = connection
            .get(1)
            .unwrap_or(&String::new())
            .split(',')
            .map(|n| n.parse().unwrap_or(0))
            .collect();

        for id in &other_ids.clone() {
            //push id to lights
            lights
                .entry(id1)
                .and_modify(|(_d, c)| c.push(*id))
                .or_insert_with(|| (0, vec![*id]));

            //push vec<ids> to lights
            lights
                .entry(*id)
                .and_modify(|(_d, c)| c.push(id1))
                .or_insert_with(|| (0, vec![id1]));
        }
    }

    lights
}

fn identify_corners(grid: &HashMap<i32, (i32, Vec<i32>)>) -> Vec<i32> {
    let mut corners = Vec::with_capacity(4);

    for id in grid.keys() {
        if grid.get(id).unwrap_or(&(0, vec![])).1.len() == 2 {
            corners.push(*id);
        }
    }

    corners
}

fn update_dists(grid: &mut HashMap<i32, (i32, Vec<i32>)>, corners: &[i32]) -> i32 {
    let mut update_stack: Vec<i32> = corners.to_vec();
    let mut updated_dists = Vec::with_capacity(grid.keys().len());
    let mut corner_dist = 1;
    let mut max_id = 0;

    while updated_dists.len() < grid.keys().len() {
        let mut new_updates: Vec<i32> = Vec::new();

        while let Some(light) = update_stack.pop() {
            if updated_dists.contains(&light) {
                continue;
            }

            grid.entry(light).and_modify(|(d, _c)| *d = corner_dist);
            updated_dists.push(light);
            new_updates.extend_from_slice(&grid.get(&light).unwrap_or(&(0, Vec::new())).1);
            max_id = light;
        }

        update_stack.append(&mut new_updates);

        corner_dist = corner_dist.saturating_add(1);
    }

    max_id
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_make_grid() {
        let input = vec![
            "7-8".to_string(),
            "6-9,8".to_string(),
            "1-4,6".to_string(),
            "5-7,6,2".to_string(),
            "9-2,4".to_string(),
            "3-1".to_string(),
            "8-3".to_string(),
        ];
        let lights = HashMap::from([
            (1, (0, vec![4, 6, 3])),
            (2, (0, vec![5, 9])),
            (3, (0, vec![1, 8])),
            (4, (0, vec![1, 9])),
            (5, (0, vec![7, 6, 2])),
            (6, (0, vec![9, 8, 1, 5])),
            (7, (0, vec![8, 5])),
            (8, (0, vec![7, 6, 3])),
            (9, (0, vec![6, 2, 4])),
        ]);

        assert_eq!(make_grid(input), lights);
    }

    #[test]
    fn test_identify_corners() {
        let lights = HashMap::from([
            (1, (0, vec![4, 6, 3])),
            (2, (0, vec![5, 9])),
            (3, (0, vec![1, 8])),
            (4, (0, vec![1, 9])),
            (5, (0, vec![7, 6, 2])),
            (6, (0, vec![9, 8, 1, 5])),
            (7, (0, vec![8, 5])),
            (8, (0, vec![7, 6, 3])),
            (9, (0, vec![6, 2, 4])),
        ]);
        let mut corners = identify_corners(&lights);
        corners.sort_unstable();

        assert_eq!(corners, vec![2, 3, 4, 7]);
    }

    #[test]
    fn test_update_dists() {
        let mut lights = HashMap::from([
            (1, (0, vec![4, 6, 3])),
            (2, (0, vec![5, 9])),
            (3, (0, vec![1, 8])),
            (4, (0, vec![1, 9])),
            (5, (0, vec![7, 6, 2])),
            (6, (0, vec![9, 8, 1, 5])),
            (7, (0, vec![8, 5])),
            (8, (0, vec![7, 6, 3])),
            (9, (0, vec![6, 2, 4])),
        ]);
        let corners = vec![2, 3, 4, 7];
        let center = update_dists(&mut lights, &corners);

        let expected = HashMap::from([
            (1, (2, vec![4, 6, 3])),
            (2, (1, vec![5, 9])),
            (3, (1, vec![1, 8])),
            (4, (1, vec![1, 9])),
            (5, (2, vec![7, 6, 2])),
            (6, (3, vec![9, 8, 1, 5])),
            (7, (1, vec![8, 5])),
            (8, (2, vec![7, 6, 3])),
            (9, (2, vec![6, 2, 4])),
        ]);
        assert_eq!(lights, expected);
        assert_eq!(center, 6);
    }
}
