use utils::process_file;

fn main() {
    if let Some(input) = process_file("2026", "2") {
        let mut total = 0_usize;
        let mut curr = 'r';
        let points = input
            .first()
            .map_or_else(String::new, std::clone::Clone::clone);

        for point in points.chars() {
            total = total.checked_add(get_dist(curr, point)).unwrap_or(total);
            curr = point;
        }

        println!("{total}");
    }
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
}
