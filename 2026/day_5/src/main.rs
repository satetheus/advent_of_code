use std::collections::HashSet;
use utils::{join_digits, process_file, split_digits, split_str};

fn main() {
    if let Some(input) = process_file("2026", "5") {
        let buttons: Vec<String> = split_str!(input.first().unwrap_or(&String::new()));

        let mut numbers: HashSet<u32> = HashSet::from([0]);
        for _i in 1..=3 {
            let mut new_numbers: HashSet<u32> = HashSet::new();

            for button in &buttons {
                for number in &numbers {
                    new_numbers.insert(push_button(*number, button));
                }
            }

            for number in new_numbers {
                numbers.insert(number);
            }
        }

        let total: u32 = numbers.iter().sum();
        println!("part1: {total:?}");

        let mut numbers: HashSet<u32> = HashSet::from([0]);
        loop {
            let mut new_numbers: HashSet<u32> = HashSet::new();

            for button in &buttons {
                for number in &numbers {
                    new_numbers.insert(push_button(*number, button));
                }
            }

            let old_len = numbers.len();

            for number in new_numbers {
                numbers.insert(number);
            }

            if old_len == numbers.len() {
                break;
            }
        }

        let total: u32 = numbers.iter().sum();
        println!("part2: {total:?}");
    }
}

fn push_button(total: u32, button: &str) -> u32 {
    let new_total;

    let vals: Vec<u32> = button
        .chars()
        .filter(char::is_ascii_digit)
        .map(|n| n.to_digit(10).unwrap_or(1))
        .collect();
    let val_1: u32 = *vals.first().unwrap_or(&10_u32);
    let val_2: u32 = *vals.get(1).unwrap_or(&10_u32);

    if button.contains('*') {
        new_total = total.saturating_mul(val_1);
    } else if button.contains('/') {
        new_total = total.strict_div(val_1);
    } else if button.contains('-') {
        let digits: Vec<u32> = split_digits(total);

        let mut new_digits = Vec::new();
        for digit in digits {
            if digit == val_1 {
                new_digits.push(val_2);
            } else {
                new_digits.push(digit);
            }
        }
        new_total = join_digits(new_digits);
    } else if button.contains('o') {
        new_total = format!("{total:o}").parse::<u32>().unwrap_or(0);
    } else if button.contains('b') {
        new_total = total.saturating_div(10);
    } else {
        new_total = total.saturating_mul(10).saturating_add(val_1);
    }

    if new_total > 9999 {
        return total;
    }

    new_total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_push_button() {
        assert_eq!(1, push_button(11, "[bksp]"));
        assert_eq!(2, push_button(4, "[/2]"));
        assert_eq!(4, push_button(9, "[/2]"));
        assert_eq!(5, push_button(11, "[/2]"));
        assert_eq!(8, push_button(81, "[bksp]"));
        assert_eq!(9, push_button(0, "[9]"));
        assert_eq!(11, push_button(9, "[oct]"));
        assert_eq!(13, push_button(11, "[oct]"));
        assert_eq!(36, push_button(4, "[*9]"));
        assert_eq!(40, push_button(81, "[/2]"));
        assert_eq!(49, push_button(99, "[/2]"));
        assert_eq!(81, push_button(9, "[*9]"));
        assert_eq!(89, push_button(81, "[1->9]"));
        assert_eq!(99, push_button(9, "[9]"));
        assert_eq!(119, push_button(11, "[9]"));
        assert_eq!(121, push_button(81, "[oct]"));
        assert_eq!(143, push_button(99, "[oct]"));
        assert_eq!(729, push_button(81, "[*9]"));
        assert_eq!(819, push_button(81, "[9]"));
        assert_eq!(891, push_button(99, "[*9]"));
        assert_eq!(999, push_button(99, "[9]"));
    }
}
