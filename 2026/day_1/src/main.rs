use std::collections::HashMap;
use utils::process_file;

fn main() {
    if let Some(input) = process_file("2026", "1") {
        let mapped = get_map(input);
        let top_3 = get_most_items(&mapped, 3);
        let top_total: i32 = top_3
            .iter()
            .map(|key| key.0.parse::<i32>().unwrap_or(0))
            .product();
        println!("{top_total}");

        let bottom_3 = get_least_items(&mapped, 3);
        dbg!(&bottom_3);
        let bottom_total: i32 = bottom_3
            .iter()
            .map(|key| key.0.parse::<i32>().unwrap_or(0))
            .product();
        println!("{bottom_total}");
    }
}

fn get_map(input: Vec<String>) -> Vec<(String, i32)> {
    let mut items = HashMap::new();
    for line in input {
        items
            .entry(line)
            .and_modify(|count: &mut i32| *count = count.checked_add(1).unwrap_or(*count))
            .or_insert(1);
    }

    let mut counts: Vec<_> = items.drain().collect();
    counts.sort_by_key(|val2| std::cmp::Reverse(val2.1));

    counts
}

fn get_most_items(input: &[(String, i32)], count: usize) -> Vec<(String, i32)> {
    input.get(0..count).unwrap_or(&[]).to_vec()
}

fn get_least_items(input: &[(String, i32)], count: usize) -> Vec<(String, i32)> {
    input
        .get(input.len().saturating_sub(count)..input.len())
        .unwrap_or(&[])
        .to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_map() {
        let input: Vec<String> = vec![
            "57".to_owned(),
            "57".to_owned(),
            "55".to_owned(),
            "57".to_owned(),
            "76".to_owned(),
            "78".to_owned(),
            "57".to_owned(),
            "45".to_owned(),
            "43".to_owned(),
            "78".to_owned(),
            "43".to_owned(),
            "76".to_owned(),
            "43".to_owned(),
            "78".to_owned(),
            "57".to_owned(),
            "45".to_owned(),
            "57".to_owned(),
            "76".to_owned(),
            "43".to_owned(),
            "43".to_owned(),
            "76".to_owned(),
        ];
        assert_eq!(
            get_map(input),
            vec![
                ("57".to_owned(), 6),
                ("43".to_owned(), 5),
                ("76".to_owned(), 4),
                ("78".to_owned(), 3),
                ("45".to_owned(), 2),
                ("55".to_owned(), 1),
            ]
        );
    }

    #[test]
    fn test_get_most_items() {
        let input = &[
            ("57".to_owned(), 6),
            ("43".to_owned(), 5),
            ("76".to_owned(), 4),
            ("78".to_owned(), 3),
            ("45".to_owned(), 2),
            ("55".to_owned(), 1),
        ];
        assert_eq!(
            get_most_items(input, 3),
            vec![
                ("57".to_owned(), 6_i32),
                ("43".to_owned(), 5),
                ("76".to_owned(), 4)
            ]
        );
    }

    #[test]
    fn test_get_least_items() {
        let input = &[
            ("57".to_owned(), 6),
            ("43".to_owned(), 5),
            ("76".to_owned(), 4),
            ("78".to_owned(), 3),
            ("45".to_owned(), 2),
            ("55".to_owned(), 1),
        ];
        assert_eq!(
            get_least_items(input, 3),
            vec![
                ("78".to_owned(), 3_i32),
                ("45".to_owned(), 2),
                ("55".to_owned(), 1)
            ]
        );
    }
}
