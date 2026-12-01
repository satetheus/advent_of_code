use std::collections::HashMap;
use utils::process_file;

fn main() {
    if let Some(input) = process_file("2026", "1") {
        let mapped = get_map(input);
        let top_3 = get_most_items(&mapped, 3);
        dbg!(&top_3);
        let total: i32 = top_3.iter().map(|key| key.0.parse::<i32>().unwrap_or(0)).product();
        dbg!(&total);
    }
}

fn get_map(input: Vec<String>) -> HashMap<String, i32> {
    let mut items = HashMap::new();
    for line in input {
        items
            .entry(line)
            .and_modify(|count: &mut i32| *count = count.checked_add(1).unwrap_or(*count))
            .or_insert(1);
    }

    items
}

fn get_most_items(input: &HashMap<String, i32>, count: usize) -> Vec<(&String, &i32)> {
    let mut counts: Vec<(&String, &i32)> = input.iter().collect();
    counts.sort_by(|val1, val2| val2.1.cmp(val1.1));
    counts.drain(count..counts.len());

    counts
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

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
            HashMap::from([
                ("57".to_owned(), 6),
                ("55".to_owned(), 1),
                ("76".to_owned(), 4),
                ("78".to_owned(), 3),
                ("45".to_owned(), 2),
                ("43".to_owned(), 5),
            ])
        );
    }

    #[test]
    fn test_get_most_items() {
        let input = HashMap::from([
            ("57".to_owned(), 6),
            ("55".to_owned(), 1),
            ("76".to_owned(), 4),
            ("78".to_owned(), 3),
            ("45".to_owned(), 2),
            ("43".to_owned(), 5),
        ]);
        assert_eq!(get_most_items(&input,3),
            vec![(&"57".to_owned(),&6_i32),(&"43".to_owned(), &5),(&"76".to_owned(), &4)]);
    }
}
