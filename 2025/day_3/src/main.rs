use utils::process_file;


fn get_joltage(battery: &str, count: usize) -> i64 {
    let mut total_num = String::new();
    let digits = battery.chars().collect::<Vec<_>>();
    let mut previous_max_index = 0;

    for position in 0..count {
        let mut max_digit = '0';
        let mut max_digit_index = 0;
        for (i, digit) in digits.iter().enumerate() {
            if i <= previous_max_index && !(position == 0 && i == 0) { continue }
            if i > digits.len()-(count-position) { continue }
            if *digit > max_digit {
                max_digit = *digit;
                max_digit_index = i;
            }
        }
        previous_max_index = max_digit_index;
        total_num.push(max_digit);
    }

    total_num.parse::<i64>().unwrap_or(0)
}


fn main() {
    match process_file("2025", "3") {
        Some(input) => {
            let mut total_part1 = 0;
            let mut total_part2 = 0;

            for line in input.clone() {
                total_part1 += get_joltage(&line, 2);
            }

            for line in input {
                total_part2 += get_joltage(&line, 12);
            }

            println!("{total_part1}");
            println!("{total_part2}");
        },
        None => (),
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_joltage() {
        assert_eq!(get_joltage("987_654_321_111_111",2), 98);
        assert_eq!(get_joltage("811_111_111_111_119",2), 89);
        assert_eq!(get_joltage("234_234_234_234_278",2), 78);
        assert_eq!(get_joltage("818_181_911_112_111",2), 92);
    }

    #[test]
    fn test_get_joltage_part2() {
        assert_eq!(get_joltage("987_654_321_111_111",12), 987_654_321_111);
        assert_eq!(get_joltage("811_111_111_111_119",12), 811_111_111_119);
        assert_eq!(get_joltage("234_234_234_234_278",12), 434_234_234_278);
        assert_eq!(get_joltage("818_181_911_112_111",12), 888_911_112_111);
    }
}
