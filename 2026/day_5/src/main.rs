use itertools::{Itertools, repeat_n};
use std::collections::HashSet;
use utils::{join_digits, process_file, split_digits, split_str};

fn main() {
    if let Some(input) = process_file("2026", "5") {
        let buttons: Vec<String> = split_str!(input.first().unwrap_or(&String::new()));

        //TODO put this in it's own function so it can be tested
        let mut numbers = HashSet::new();

        for combo in &buttons {
            numbers.insert(push_buttons(vec![&combo]));
        }

        for combo in repeat_n(buttons.iter(), 2).multi_cartesian_product() {
            numbers.insert(push_buttons(combo));
        }

        for combo in repeat_n(buttons.iter(), 3).multi_cartesian_product() {
            numbers.insert(push_buttons(combo));
        }

        //TODO check combinations because push_buttons is correct
        let total: u32 = numbers.iter().sum();
        println!("{total:?}");
    }
}

fn push_buttons(buttons: Vec<&String>) -> u32 {
    let mut total: u32 = 0;

    // this is absoutely ridiculous
    for button in buttons {
        let prev_total = total;

        let vals: Vec<u32> = button
            .chars()
            .filter(char::is_ascii_digit)
            .map(|n| n.to_digit(10).unwrap_or(1))
            .collect();

        if button.contains('*') {
            total = total.saturating_mul(*vals.first().unwrap_or(&1_u32));
        } else if button.contains('/') {
            total = total.strict_div(*vals.first().unwrap_or(&1_u32));
        } else if button.contains('-') {
            let val1: u32 = *vals.first().unwrap_or(&10_u32);
            let val2: u32 = *vals.get(1).unwrap_or(&10_u32);

            let mut digits: Vec<u32> = split_digits(total);
            let replace: Vec<_> = digits
                .iter()
                .enumerate()
                .filter(|&(_, n)| *n == val1)
                .map(|(i, _)| i)
                .collect();
            for change in replace {
                digits[change] = val2;
            }
            total = join_digits(digits);
        } else if button.contains('o') {
            total = format!("{total:o}").parse::<u32>().unwrap_or(0);
        } else if button.contains('b') {
            total = total.saturating_div(10);
        } else {
            total = total
                .saturating_mul(10)
                .saturating_add(*vals.first().unwrap_or(&1_u32));
        }

        if total > 9999 {
            total = prev_total;
            break;
        }
    }

    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_push_buttons() {
        assert_eq!(
            1,
            push_buttons(vec![
                &"[9]".to_string(),
                &"[oct]".to_string(),
                &"[bksp]".to_string()
            ])
        );
        assert_eq!(
            2,
            push_buttons(vec![
                &"[9]".to_string(),
                &"[/2]".to_string(),
                &"[/2]".to_string()
            ])
        );
        assert_eq!(
            4,
            push_buttons(vec![&"[9]".to_string(), &"[/2]".to_string()])
        );
        assert_eq!(
            5,
            push_buttons(vec![
                &"[9]".to_string(),
                &"[oct]".to_string(),
                &"[/2]".to_string()
            ])
        );
        assert_eq!(
            8,
            push_buttons(vec![
                &"[9]".to_string(),
                &"[*9]".to_string(),
                &"[bksp]".to_string()
            ])
        );
        assert_eq!(9, push_buttons(vec![&"[9]".to_string()]));
        assert_eq!(
            11,
            push_buttons(vec![&"[9]".to_string(), &"[oct]".to_string()])
        );
        assert_eq!(
            13,
            push_buttons(vec![
                &"[9]".to_string(),
                &"[oct]".to_string(),
                &"[oct]".to_string()
            ])
        );
        assert_eq!(
            36,
            push_buttons(vec![
                &"[9]".to_string(),
                &"[/2]".to_string(),
                &"[*9]".to_string()
            ])
        );
        assert_eq!(
            40,
            push_buttons(vec![
                &"[9]".to_string(),
                &"[*9]".to_string(),
                &"[/2]".to_string()
            ])
        );
        assert_eq!(
            49,
            push_buttons(vec![
                &"[9]".to_string(),
                &"[9]".to_string(),
                &"[/2]".to_string()
            ])
        );
        assert_eq!(
            81,
            push_buttons(vec![&"[9]".to_string(), &"[*9]".to_string()])
        );
        assert_eq!(
            89,
            push_buttons(vec![
                &"[9]".to_string(),
                &"[*9]".to_string(),
                &"[1->9]".to_string()
            ])
        );
        assert_eq!(
            99,
            push_buttons(vec![&"[9]".to_string(), &"[9]".to_string()])
        );
        assert_eq!(
            119,
            push_buttons(vec![
                &"[9]".to_string(),
                &"[oct]".to_string(),
                &"[9]".to_string()
            ])
        );
        assert_eq!(
            121,
            push_buttons(vec![
                &"[9]".to_string(),
                &"[*9]".to_string(),
                &"[oct]".to_string()
            ])
        );
        assert_eq!(
            143,
            push_buttons(vec![
                &"[9]".to_string(),
                &"[9]".to_string(),
                &"[oct]".to_string()
            ])
        );
        assert_eq!(
            729,
            push_buttons(vec![
                &"[9]".to_string(),
                &"[*9]".to_string(),
                &"[*9]".to_string()
            ])
        );
        assert_eq!(
            819,
            push_buttons(vec![
                &"[9]".to_string(),
                &"[*9]".to_string(),
                &"[9]".to_string()
            ])
        );
        assert_eq!(
            891,
            push_buttons(vec![
                &"[9]".to_string(),
                &"[9]".to_string(),
                &"[*9]".to_string()
            ])
        );
        assert_eq!(
            999,
            push_buttons(vec![
                &"[9]".to_string(),
                &"[9]".to_string(),
                &"[9]".to_string()
            ])
        );
    }
}
