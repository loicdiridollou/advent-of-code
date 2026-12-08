use std::collections::{HashMap, VecDeque};

use regex::Regex;

#[derive(Debug)]
enum Op<'a> {
    Location { r: i32, c: i32 },
    Relative { point: &'a str, r: i32, c: i32 },
    Middle { left: &'a str, right: &'a str },
}

pub fn solve(_input: &str) -> String {
    let op_location = Regex::new(r"^(.+) is at (\d+),(\d+)$").unwrap();
    let op_relative = Regex::new(r"^(.+) is ([+,-]\d+),([+,-]\d+) from (.+)$").unwrap();
    let op_middle = Regex::new(r"^(.+) is between (.+) and (.+)$").unwrap();

    let mut map: HashMap<&str, Op> = HashMap::new();

    for instr in _input.lines() {
        match instr {
            s if op_location.is_match(s) => {
                let v1 = op_location
                    .captures(instr)
                    .unwrap()
                    .get(1)
                    .map(|c| c.as_str())
                    .unwrap();
                let v2 = op_location
                    .captures(instr)
                    .unwrap()
                    .get(2)
                    .map(|c| c.as_str().parse::<i32>().unwrap())
                    .unwrap();
                let v3 = op_location
                    .captures(instr)
                    .unwrap()
                    .get(3)
                    .map(|c| c.as_str().parse::<i32>().unwrap())
                    .unwrap();
                map.insert(v1, Op::Location { r: v2, c: v3 });
            }

            s if op_relative.is_match(s) => {
                let v1 = op_relative
                    .captures(instr)
                    .unwrap()
                    .get(1)
                    .map(|c| c.as_str())
                    .unwrap();
                let v2 = op_relative
                    .captures(instr)
                    .unwrap()
                    .get(2)
                    .map(|c| c.as_str().parse::<i32>().unwrap())
                    .unwrap();
                let v3 = op_relative
                    .captures(instr)
                    .unwrap()
                    .get(3)
                    .map(|c| c.as_str().parse::<i32>().unwrap())
                    .unwrap();
                let v4 = op_relative
                    .captures(instr)
                    .unwrap()
                    .get(4)
                    .map(|c| c.as_str())
                    .unwrap();
                map.insert(
                    v1,
                    Op::Relative {
                        point: v4,
                        r: v2,
                        c: v3,
                    },
                );
            }

            s if op_middle.is_match(s) => {
                let v1 = op_middle
                    .captures(s)
                    .unwrap()
                    .get(1)
                    .map(|c| c.as_str())
                    .unwrap();
                let v2 = op_middle
                    .captures(s)
                    .unwrap()
                    .get(2)
                    .map(|c| c.as_str())
                    .unwrap();
                let v3 = op_middle
                    .captures(s)
                    .unwrap()
                    .get(3)
                    .map(|c| c.as_str())
                    .unwrap();
                map.insert(
                    v1,
                    Op::Middle {
                        left: v2,
                        right: v3,
                    },
                );
            }
            _ => println!("Can't parse"),
        }
    }

    let mut final_map: HashMap<&str, (i32, i32)> = HashMap::new();
    let mut queue: VecDeque<(&str, Op)> = map.into_iter().collect();

    while let Some(curr) = queue.pop_front() {
        match curr.1 {
            Op::Location { r, c } => {
                final_map.insert(curr.0, (r, c));
            }
            Op::Relative { point, r, c } => {
                if final_map.contains_key(point) {
                    let new_point = final_map.get(point).unwrap();
                    final_map.insert(curr.0, (new_point.0 + r, new_point.1 + c));
                } else {
                    queue.push_back(curr);
                }
            }
            Op::Middle { left, right } => {
                if final_map.contains_key(left) && final_map.contains_key(right) {
                    let pl = final_map.get(left).unwrap();
                    let p2 = final_map.get(right).unwrap();
                    final_map.insert(curr.0, ((pl.0 + p2.0) / 2, (pl.1 + p2.1) / 2));
                } else {
                    queue.push_back(curr);
                }
            }
        };
        if final_map.contains_key("SHOVEL") {
            break;
        }
    }

    let shovel = final_map.get("SHOVEL").unwrap();

    format!("{},{}", shovel.0, shovel.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE), "10185,13797");
    }
}
