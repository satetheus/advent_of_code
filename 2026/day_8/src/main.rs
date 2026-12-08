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
                },
                ["Password", "start:", size] => {
                    start = size.parse::<usize>().unwrap_or(0);
                },
                ["Password", "length:", size] => {
                    len = size.parse::<usize>().unwrap_or(0);
                },
                _ => ()
            }
        }

        let part1 = get_pass(&seed, start, len);
        println!("password: {part1}");
    }
}

fn get_pass(seed: &str, start: usize, len: usize) -> String {
    let mut seed_list: Vec<String> = seed
        .split("")
        .filter(|n| !n.is_empty())
        .map(ToString::to_string)
        .collect();

    for i in 0..start {
        let temp = &mut seed_list[i..=(i+i)].to_vec();
        temp.reverse();
        seed_list.extend_from_slice(temp);
    }

    seed_list[start - 1..start - 1 + len].join("")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_pass() {
        assert_eq!(get_pass("abcde", 60, 8), "dceacbed".to_string());
    }
}
