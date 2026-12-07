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

        update_dists(&mut grid, &[2026]);

        // this fucking -1 was so important because I decided to count starting
        // at one, rather than zero. fuck.
        let dist1 = grid.get(&1).unwrap_or(&(0, vec![])).0 - 1;
        let dist2 = grid.get(&2).unwrap_or(&(0, vec![])).0 - 1;
        let dist3 = grid.get(&3).unwrap_or(&(0, vec![])).0 - 1;

        let center1 = (47, 30);
        let center2 = (29, 59);
        let center3 = (56, 35);

        // find the line
        let found = check_all_combos(center1, dist1, center2, dist2, center3, dist3);

        let mut test_point = found.2;
        let mut loop_total = 0;
        let direction = (
            (found.0.0 - test_point.0) / (found.0.0 - test_point.0).abs(),
            (found.0.1 - test_point.1) / (found.0.1 - test_point.1).abs(),
        );
        dbg!(direction);

        // this jagged piece of shit of a codeblock doesn't do anything helpful
        while dist1 != get_distance(test_point, center1) {
            if dist1 < get_distance(test_point, center1) {
                test_point.0 += direction.0;
                test_point.1 += direction.1;
            } else if dist1 > get_distance(test_point, center1) {
                test_point.0 -= direction.0;
                test_point.1 -= direction.1;
            }
            dbg!(test_point);
            dbg!(dist1, get_distance(test_point, center1));
            loop_total += 1;
            if loop_total > 100 {
                break;
            }
        }
        dbg!(test_point);
        dbg!(dist1 == get_distance(test_point, center1));
        dbg!(dist2 == get_distance(test_point, center2));
        dbg!(dist3 == get_distance(test_point, center3));
    }
}

const fn get_distance((x1, y1): (i32, i32), (x2, y2): (i32, i32)) -> i32 {
    (x1 - x2).abs() + (y1 - y2).abs()
}

// what the fuck.
fn check_all_combos(
    center1: (i32, i32),
    dist1: i32,
    center2: (i32, i32),
    dist2: i32,
    center3: (i32, i32),
    dist3: i32,
) -> ((i32, i32), (i32, i32), (i32, i32)) {
    for i in 0..=64 {
        let new_1 = (
            center1.0 + dist1 * cycle(i),
            center1.1 + dist1 * cycle(i + 1),
        );
        let new_2 = (
            center2.0 + dist2 * cycle(i / 4),
            center2.1 + dist2 * cycle(i / 4 + 1),
        );
        let new_3 = (
            center3.0 + dist3 * cycle(i / 16),
            center3.1 + dist3 * cycle(i / 16 + 1),
        );
        if collinear_check(new_1, new_2, new_3) {
            return (new_1, new_2, new_3);
        }
    }

    ((0, 0), (0, 0), (0, 0))
}

// this was not a good idea
// geneva drive inspired bullshit
const fn cycle(input: i32) -> i32 {
    // cycles through 0, 1, 0, -1 given an input number
    i32::pow(-1, (input / 2).unsigned_abs()) * (input % 2)
}

const fn collinear_check((x1, y1): (i32, i32), (x2, y2): (i32, i32), (x3, y3): (i32, i32)) -> bool {
    if x1 * (y2 - y3) + x2 * (y3 - y1) + x3 * (y1 - y2) == 0 {
        return true;
    }

    false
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

        update_dists(&mut lights, &[1]);
        assert_eq!(lights.get(&6).unwrap_or(&(0, vec![])).0, 2);
    }

    #[test]
    fn test_collinear_check() {
        assert!(collinear_check((0, 2), (2, 0), (4, -2)));
        assert!(!collinear_check((1, 2), (2, 3), (4, -2)));
    }

    #[test]
    fn test_check_all_combos() {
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
        update_dists(&mut lights, &[7]);

        let dist1 = lights.get(&1).unwrap_or(&(0, vec![])).0 - 1;
        let dist2 = lights.get(&2).unwrap_or(&(0, vec![])).0 - 1;
        let dist3 = lights.get(&3).unwrap_or(&(0, vec![])).0 - 1;
        let center1 = (1, -2);
        let center2 = (0, 0);
        let center3 = (2, -2);

        let output = check_all_combos(center1, dist1, center2, dist2, center3, dist3);
        assert_eq!(output, ((1, 1), (0, 2), (2, 0)));
    }

    #[test]
    fn test_cycle() {
        assert_eq!(cycle(0), 0);
        assert_eq!(cycle(1), 1);
        assert_eq!(cycle(2), 0);
        assert_eq!(cycle(3), -1);
        assert_eq!(cycle(4), 0);
        assert_eq!(cycle(5), 1);
        assert_eq!(cycle(6), 0);
        assert_eq!(cycle(7), -1);
    }

    #[test]
    fn test_get_distance() {
        assert_eq!(get_distance((0, 0), (2, -2)), 4);
    }
}
