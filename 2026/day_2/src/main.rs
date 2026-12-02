use utils::process_file;

fn main() {
    if let Some(input) = process_file("2026", "2") {
        let mut total_1 = 0_usize;
        let mut curr = 'r';
        let points = input
            .first()
            .map_or_else(String::new, std::clone::Clone::clone);

        for point in points.chars() {
            total_1 = total_1
                .checked_add(get_dist(curr, point))
                .unwrap_or(total_1);
            curr = point;
        }

        println!("{total_1}");

        curr = 'r';
        let mut total_2 = 0_usize;

        for point in arrange_instructions(&points) {
            total_2 = total_2
                .checked_add(get_dist(curr, point))
                .unwrap_or(total_2);
            curr = point;
        }

        println!("{total_2}");
    }
}

fn arrange_instructions(instructions: &str) -> Vec<char> {
    let mut arranged: Vec<Vec<char>> = vec![vec![]; 6];
    let points = ['r', 'v', 'b', 'g', 'y', 'o'];

    for i in instructions.chars() {
        let point = points.iter().position(|n| *n == i).unwrap_or(usize::MAX);

        arranged.get_mut(point).unwrap_or(&mut vec![]).push(i);
    }

    arranged.into_iter().flatten().collect()
}

fn get_dist(curr: char, next: char) -> usize {
    let order = ['r', 'o', 'y', 'g', 'b', 'v'];
    let curr_index = order.iter().position(|&n| n == curr).unwrap_or(usize::MAX);
    let next_index = order.iter().position(|&n| n == next).unwrap_or(usize::MAX);

    if curr == next {
        6
    } else if curr_index > next_index {
        6_usize
            .checked_add(next_index)
            .unwrap_or(0)
            .saturating_sub(curr_index)
    } else {
        next_index.saturating_sub(curr_index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_dist() {
        assert_eq!(get_dist('r', 'r'), 6);
        assert_eq!(get_dist('r', 'o'), 1);
        assert_eq!(get_dist('o', 'y'), 1);
        assert_eq!(get_dist('y', 'g'), 1);
        assert_eq!(get_dist('o', 'y'), 1);
        assert_eq!(get_dist('b', 'o'), 3);
    }

    #[test]
    fn test_arrange_instructions() {
        assert_eq!(
            arrange_instructions("rybryb"),
            vec!['r', 'r', 'b', 'b', 'y', 'y']
        );
        assert_eq!(
            arrange_instructions("vrvbvg"),
            vec!['r', 'v', 'v', 'v', 'b', 'g']
        );
        assert_eq!(
            arrange_instructions("groovyyoyo"),
            vec!['r', 'v', 'g', 'y', 'y', 'y', 'o', 'o', 'o', 'o']
        );
    }
}
