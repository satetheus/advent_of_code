use std::collections::HashSet;
use std::fs;
use std::path::Path;
use utils::split_str;

fn main() {
    let ranges = process_file("day_2_input.txt");
    let mut total_p1: i64 = 0;
    let mut total_p2: i64 = 0;
    for range in &ranges {
        let invalids = find_invalid_ids(range);
        total_p1 = total_p1.checked_add(invalids.0.iter().sum::<i64>()).unwrap_or(total_p1);
        total_p2 = total_p2.checked_add(invalids.1.iter().sum::<i64>()).unwrap_or(total_p2);
    }
    println!("Part 1: {total_p1:?}");
    println!("Part 2: {total_p2:?}");
}

fn process_file(filename: impl AsRef<Path>) -> Vec<(i64, i64)> {
    let file = fs::read_to_string(filename).expect("file not found");
    let contents = file.strip_suffix("\n").unwrap_or(&file);

    let mut split_lines: Vec<(i64, i64)> = vec![];
    let lines: Vec<String> = split_str!(contents, ',');
    for line in lines {
        let (low, high) = line.split_once('-').unwrap_or(("0", "0"));
        split_lines.push((
            low.parse::<i64>().unwrap_or(0),
            high.parse::<i64>().unwrap_or(0),
        ));
    }

    split_lines
}

fn find_invalid_ids(range: &(i64, i64)) -> (Vec<i64>, HashSet<i64>) {
    let mut invalids_p1: Vec<i64> = vec![];
    let mut invalids_p2: HashSet<i64> = HashSet::new();

    for i in range.0..=range.1 {
        let id = i.to_string();
        let chunks = get_multiples(id.len());
        for chunk_size in chunks {
            if check_id_by_chunk(&id, chunk_size) {
                if id.len() % 2 == 0 && chunk_size == id.len() / 2 {
                    invalids_p1.push(i);
                }

                invalids_p2.insert(i);
            }
        }
    }

    (invalids_p1, invalids_p2)
}

fn get_multiples(num: usize) -> Vec<usize> {
    (1..=num / 2).filter(|i| num.is_multiple_of(*i)).collect()
}

fn check_id_by_chunk(id: &str, chunk_size: usize) -> bool {
    let mut test = id.as_bytes().chunks(chunk_size);
    let chunk_1 = test.next().unwrap_or(b"");

    test.all(|n| n == chunk_1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_id_by_chunk() {
        assert!(check_id_by_chunk("11", 1));
        assert!(!check_id_by_chunk("12", 1));
        assert!(!check_id_by_chunk("1011", 2));
        assert!(check_id_by_chunk("1010", 2));
        assert!(!check_id_by_chunk("1010", 1));
    }

    #[test]
    fn test_find_invalid_ids() {
        assert_eq!(
            find_invalid_ids(&(11, 22)),
            (vec![11, 22], HashSet::from([11, 22]))
        );
        assert_eq!(
            find_invalid_ids(&(95, 115)),
            (vec![99], HashSet::from([99, 111]))
        );
        assert_eq!(
            find_invalid_ids(&(998, 1012)),
            (vec![1010], HashSet::from([999, 1010]))
        );
        assert_eq!(
            find_invalid_ids(&(1_188_511_880, 1_188_511_890)),
            (vec![1_188_511_885], HashSet::from([1_188_511_885]))
        );
        assert_eq!(
            find_invalid_ids(&(222_220, 222_224)),
            (vec![222_222], HashSet::from([222_222]))
        );
        assert_eq!(
            find_invalid_ids(&(1_698_522, 1_698_528)),
            (vec![], HashSet::from([]))
        );
        assert_eq!(
            find_invalid_ids(&(446_443, 446_449)),
            (vec![446_446], HashSet::from([446_446]))
        );
        assert_eq!(
            find_invalid_ids(&(38_593_856, 38_593_862)),
            (vec![38_593_859], HashSet::from([38_593_859]))
        );
        assert_eq!(
            find_invalid_ids(&(2_121_212_118, 2_121_212_124)),
            (vec![], HashSet::from([2_121_212_121]))
        );
    }

    #[test]
    fn test_get_multiples() {
        assert_eq!(get_multiples(6), vec![1, 2, 3]);
        assert_eq!(get_multiples(5), vec![1]);
        assert_eq!(get_multiples(2), vec![1]);
    }
}
