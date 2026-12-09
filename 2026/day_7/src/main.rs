use std::collections::HashMap;
use utils::process_file;

fn main() {
    if let Some(input) = process_file("2026", "7") {
        let mut map = HashMap::new();

        for (i, line) in input.iter().enumerate() {
            let id = input
                .get(i)
                .map_or("", |n| n)
                .split_whitespace()
                .next()
                .unwrap_or("");
            map.insert(id.to_string(), line.clone());
        }

        let shovel_location = parse_line(map.get("SHOVEL").map_or("", |n| n), &map);
        println!("Shovel Location: {shovel_location:?}");

        let x_location = parse_line(map.get("X").map_or("", |n| n), &map);
        println!("X Location: {x_location:?}");
    }
}

#[derive(PartialEq, Debug)]
struct Point {
    x: i32,
    y: i32,
}

impl From<&str> for Point {
    fn from(input: &str) -> Self {
        let coordinates: Vec<_> = input.split(',').collect();

        Self {
            x: coordinates
                .first()
                .unwrap_or(&"")
                .parse::<i32>()
                .unwrap_or(0),
            y: coordinates
                .get(1)
                .unwrap_or(&"")
                .parse::<i32>()
                .unwrap_or(0),
        }
    }
}

fn parse_line(line: &str, map: &HashMap<String, String>) -> Point {
    match line.split_whitespace().collect::<Vec<_>>().as_slice() {
        [_, "is", "at", point] => Point::from(*point),
        [_, "is", delta, "from", p1] => {
            let point1 = parse_line(map.get(*p1).unwrap_or(&String::new()), map);
            let point2 = Point::from(*delta);
            point_add(&point1, &point2)
        }
        [_, "is", "between", p1, "and", p2] => {
            let point1 = parse_line(map.get(*p1).unwrap_or(&String::new()), map);
            let point2 = parse_line(map.get(*p2).unwrap_or(&String::new()), map);
            point_avg(&point1, &point2)
        }
        _ => Point::from(""),
    }
}

const fn point_add(p1: &Point, p2: &Point) -> Point {
    Point {
        x: p1.x + p2.x,
        y: p1.y + p2.y,
    }
}

const fn point_avg(p1: &Point, p2: &Point) -> Point {
    Point {
        x: i32::midpoint(p1.x, p2.x),
        y: i32::midpoint(p1.y, p2.y),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_full_thing() {
        let input = [
            "A is at 10606,13707".to_string(),
            "B is +17,-161 from A".to_string(),
            "C is -91,+60 from D".to_string(),
            "E is at 10379,13888".to_string(),
            "G is +0,-0 from H".to_string(),
            "SHOVEL is between F and C".to_string(),
            "F is at 9960,13817".to_string(),
            "D is between E and B".to_string(),
        ];
        let mut map = HashMap::new();

        for (i, line) in input.iter().enumerate() {
            let id = input
                .get(i)
                .map_or("", |n| n)
                .split_whitespace()
                .next()
                .unwrap_or("");
            map.insert(id.to_string(), line.clone());
        }

        let location = parse_line(map.get("SHOVEL").map_or("", |n| n), &map);
        assert_eq!(location, Point::from("10185,13797"));
    }

    #[test]
    fn test_point_functions() {
        assert_eq!(
            point_avg(&Point::from("123,456"), &Point::from("121,464")),
            Point::from("122,460")
        );
        assert_eq!(
            point_add(&Point::from("-2,+8"), &Point::from("123,456")),
            Point::from("121,464")
        );
    }
}
