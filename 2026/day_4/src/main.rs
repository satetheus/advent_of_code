use std::collections::HashMap;
use utils::{ToCharVecExt, process_file};

fn main() {
    if let Some(input) = process_file("2026", "4") {
        let mut total: usize = 0;
        let barcodes = input.to_char_vec();

        for barcode in barcodes {
            total = total.saturating_add(count_instructions(&barcode));
        }

        println!("{total}");

        let big = input.join("").chars().collect::<Vec<char>>();

        println!("{}", count_instructions(&big));
    }
}

fn count_instructions(barcode: &[char]) -> usize {
    let mut codes = Vec::new();

    for (index, code) in barcode.iter().enumerate() {
        if *code != '?' {
            codes.push((index, code));
        }
    }

    for tester in 1..=barcode.len() {
        let mut break_point = false;
        let mut validator: HashMap<usize, char> = HashMap::new();

        for code in &codes {
            if validator
                .entry(
                    (code.0.saturating_add(1))
                        .checked_rem(tester)
                        .unwrap_or(usize::MAX),
                )
                .or_insert(*code.1)
                != code.1
            {
                break_point = true;
                break;
            }
        }

        if !break_point {
            return tester;
        }
    }

    usize::MAX
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_instructions() {
        assert_eq!(
            count_instructions(&"rgbrgbrgbr".chars().collect::<Vec<char>>()),
            3
        );
        assert_eq!(count_instructions(&"rv?".chars().collect::<Vec<char>>()), 2);
        assert_eq!(
            count_instructions(&"o??v???y".chars().collect::<Vec<char>>()),
            5
        );
        assert_eq!(
            count_instructions(&"??bg?v??".chars().collect::<Vec<char>>()),
            4
        );
        assert_eq!(
            count_instructions(&"??b?????".chars().collect::<Vec<char>>()),
            1
        );
        assert_eq!(count_instructions(&"???".chars().collect::<Vec<char>>()), 1);
    }
}
