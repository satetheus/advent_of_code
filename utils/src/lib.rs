// todo! these imports should be setup so they only are brought in if
// process_file is.
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn process_file(year: &str, day: &str) -> Option<Vec<String>> {
    let filename = "inputs/day_".to_owned() + day + "_input.txt";
    match File::open(filename) {
        Ok(file) => {
            let contents = BufReader::new(file);

            Some(
                contents
                    .lines()
                    .map(|n| n.expect("couldn't parse line"))
                    .collect::<Vec<String>>(),
            )
        }
        Err(_) => {
            println!("File: 'inputs/day_{day}_input.txt' not found");
            println!("Please download it from:");
            println!("https://adventofcode.com/{year}/day/{day}/input");
            None
        }
    }
}

#[derive(Debug, Ord, PartialOrd, Eq, PartialEq)]
pub struct Matrix<T> {
    pub width: usize,
    pub height: usize,
    pub items: Vec<T>,
}

impl<T> From<Vec<Vec<T>>> for Matrix<T> {
    fn from(input: Vec<Vec<T>>) -> Self {
        Matrix {
            width: input.first().unwrap_or(&vec![]).len(),
            height: input.len(),
            items: input.into_iter().flatten().collect(),
        }
    }
}

impl<T> Matrix<T> {
    pub fn get_item(&self, (x, y): (usize, usize)) -> Option<&T> {
        if x >= self.width || y >= self.height {
            return None;
        }
        self.items.get(y.saturating_mul(self.width).saturating_add(x))
    }

    #[allow(unused)]
    pub fn update_item(&mut self, (x, y): (usize, usize), value: T) {
        let location = y.saturating_mul(self.width) - 1 + x;
        if let Some(_) = self.items.get(location) {
            self.items[location] = value;
        }
    }

    pub fn sub_matrix(&self, from: (usize, usize), to: (usize, usize)) -> Self
    where
        T: Copy,
    {
        let mut items = vec![];
        for y in from.1..=to.1 {
            for x in from.0..=to.0 {
                if let Some(item) = self.get_item((x, y)) {
                    items.push(*item);
                }
            }
        }

        Matrix {
            width: to.0 - from.0 + 1,
            height: to.1 - from.1 + 1,
            items: items,
        }
    }

    pub fn get_neighbors(&self, point: (usize, usize)) -> [(usize, usize); 4] {
        [
            (point.0.saturating_add(1), point.1),
            (point.0, point.1.saturating_add(1)),
            (point.0.checked_sub(1).unwrap_or(usize::MAX), point.1),
            (point.0, point.1.checked_sub(1).unwrap_or(usize::MAX)),
        ]
    }
}

pub trait ToCharVecExt {
    fn to_char_vec(&self) -> Vec<Vec<char>>;
}

impl ToCharVecExt for Vec<String> {
    fn to_char_vec(&self) -> Vec<Vec<char>> {
        self.iter()
            .map(|n| n.chars().collect::<Vec<char>>())
            .collect::<Vec<_>>()
    }
}

pub fn transpose<T>(input: Vec<Vec<T>>) -> Vec<Vec<T>> {
    let len = input[0].len();
    let mut iters: Vec<_> = input.into_iter().map(|n| n.into_iter()).collect();
    (0..len)
        .map(|_| {
            iters
                .iter_mut()
                .map(|n| n.next().expect("couldn't parse"))
                .collect::<Vec<T>>()
        })
        .collect()
}

pub trait GetItemExt<T> {
    fn get_item(&self, x: usize, y: usize) -> Option<&T>;
}

impl<T> GetItemExt<T> for &[Vec<T>] {
    fn get_item(&self, x: usize, y: usize) -> Option<&T> {
        let row = self.get(y);
        match row {
            Some(val) => {
                return val.get(x);
            }
            None => {
                return None;
            }
        }
    }
}

pub fn split_digits(num: u32) -> Vec<u32> {
    let mut digits = Vec::new();
    let mut remaining = num;

    while remaining > 0 {
        digits.push(remaining.strict_rem(10));
        remaining = remaining.strict_div(10);
    }
    digits.reverse();

    digits
}

pub fn join_digits(digits: Vec<u32>) -> u32 {
    let mut total: u32 = 0;

    for digit in digits {
        total = total.saturating_mul(10).saturating_add(digit);
    }

    total
}

#[macro_export]
macro_rules! split_str {
    ($input: expr) => {
        $input.split_whitespace().map(String::from).collect()
    };
    // todo! implement a way to have unordered optional parameters
    ($input: expr, $split_val:expr) => {
        $input
            .split($split_val)
            .map(|n| n.parse().expect("could not convert"))
            .collect()
    };
    ($input: expr, $split_val:expr, $drop: expr) => {
        $input
            .split($split_val)
            .map(|n| n.replace($drop, "").parse().expect("could not convert"))
            .collect()
    };
}
