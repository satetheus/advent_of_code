use utils::process_file;

fn main() {
    if let Some(input) = process_file("2026", "8") {
        let mut seed = String::new();
        let mut start = 0_usize;
        let mut len = 0_usize;

        for line in input {
            match line.split_whitespace().collect::<Vec<_>>().as_slice() {
                ["Seed:", string] => {
                    seed = string.to_string();
                }
                ["Password", "start:", size] => {
                    start = size.parse::<usize>().unwrap_or(0);
                }
                ["Password", "length:", size] => {
                    len = size.parse::<usize>().unwrap_or(0);
                }
                _ => (),
            }
        }

        let part1 = get_pass(&seed, start, len);
        println!("password: {part1}");

        let part2 = get_pass(&seed, start + 100_000_000_000_000, len);
        println!("password 2: {part2}");
    }
}

fn get_pass(seed: &str, start: usize, len: usize) -> String {
    let seed_list: Vec<String> = seed
        .split("")
        .filter(|n| !n.is_empty())
        .map(ToString::to_string)
        .collect();

    let mut answer: Vec<String> = vec![];
    for i in start - 1..len + start - 1 {
        let mut prev_i = i;
        while prev_i >= seed.len() {
            let (n, sum) = get_highest_sum(prev_i - (seed.len() - 1));
            prev_i = n + sum + seed.len() - prev_i - 2;
        }
        answer.push(seed_list.get(prev_i).unwrap_or(&String::new()).clone());
    }

    answer.join("")
}

const fn get_highest_sum(input: usize) -> (usize, usize) {
    let mut sum = 1;

    while usize::midpoint(sum * sum, sum) < input {
        sum += 1;
    }

    (sum, usize::midpoint(sum * sum, sum))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_pass() {
        assert_eq!(get_pass("abcde", 22, 5), "debca".to_string());
        assert_eq!(get_pass("abcde", 60, 8), "dceacbed".to_string());
    }

    #[test]
    fn test_get_highest_sum() {
        assert_eq!(get_highest_sum(16), (6, 21));
        assert_eq!(get_highest_sum(10), (4, 10));
        assert_eq!(get_highest_sum(9), (4, 10));
    }
}
