use utils::process_file;

fn main() {
    if let Some(input) = process_file("2026", "11") {
        let mut running_id = 2026;
        for line in input {
            running_id = parse_line(running_id, &line);
        }

        println!("Part 1: {running_id}");
    }
}

fn parse_line(input: i64, line: &str) -> i64 {
    match line.split_whitespace().collect::<Vec<_>>().as_slice() {
        ["acc", "=", "acc", "+", val] => input.saturating_add(val.parse::<i64>().unwrap_or(0)),
        ["acc", "=", val, "-", "acc"] => val.parse::<i64>().unwrap_or(0).saturating_sub(input),
        ["acc", "=", "acc", "+", val, "if", "acc", condition, val2] => {
            if (*condition == ">" && input > val2.parse::<i64>().unwrap_or(0))
                || (*condition == "<" && input < val2.parse::<i64>().unwrap_or(0))
            {
                dbg!(&input, condition, &val2);
                println!();
                return input.saturating_add(val.parse::<i64>().unwrap_or(0));
            }

            input
        }
        ["acc", "=", val, "-", "acc", "if", "acc", condition, val2] => {
            if (*condition == ">" && input > val2.parse::<i64>().unwrap_or(0))
                || (*condition == "<" && input < val2.parse::<i64>().unwrap_or(0))
            {
                dbg!(&input, condition, &val2);
                println!();
                return val.parse::<i64>().unwrap_or(0).saturating_sub(input);
            }

            input
        }
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_line() {
        assert_eq!(parse_line(2026, "acc = acc + 48 if acc < 460"), 2026);
        assert_eq!(parse_line(2026, "acc = 1538 - acc"), -488);
        assert_eq!(parse_line(-488, "acc = 2109 - acc if acc > 1055"), -488);
        assert_eq!(parse_line(-488, "acc = acc + 513"), 25);
        assert_eq!(parse_line(25, "acc = acc + -8 if acc > 1554"), 25);
        assert_eq!(parse_line(25, "acc = 3937 - acc"), 3912);
        assert_eq!(parse_line(3912, "acc = 4773 - acc if acc > 2385"), 861);
        assert_eq!(parse_line(861, "acc = acc + 1 if acc > 2380"), 861);
        assert_eq!(parse_line(861, "acc = 4765 - acc if acc < 2382"), 3904);
        assert_eq!(parse_line(3904, "acc = acc + -1 if acc < 2384"), 3904);
        assert_eq!(parse_line(3904, "acc = 4769 - acc if acc < 2385"), 3904);
        assert_eq!(parse_line(3904, "acc = acc + -359"), 3545);
    }
}
