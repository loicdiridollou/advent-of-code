use std::collections::HashSet;

use regex::Regex;

#[derive(Default, Clone)]
struct Engine {
    value: i32,
}

impl Engine {
    fn apply(&mut self, op: &Op) {
        let next = match op {
            Op::Append(value) => self.value * 10 + value,
            Op::Multiply(value) => self.value * value,
            Op::Divide(value) => self.value / value,
            Op::Replace {
                target,
                replacement,
            } => self
                .value
                .to_string()
                .replace(&target.to_string(), &replacement.to_string())
                .parse::<i32>()
                .unwrap(),
            Op::Octalize => format!("{:o}", self.value).parse::<i32>().unwrap(),
            Op::Backspace => self.value / 10,
        };
        if next <= 9999 {
            self.value = next;
        }
    }
}

#[derive(Debug)]
enum Op {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace { target: i32, replacement: i32 },
    Octalize,
    Backspace,
}

fn parse_instructions(instructions: Vec<&str>) -> Vec<Op> {
    let reg_press = Regex::new(r"^\[(.{1})\]$").unwrap();
    let multiply = Regex::new(r"^\[\*(.*)\]$").unwrap();
    let divide = Regex::new(r"^\[\/(.*)\]$").unwrap();
    let replace = Regex::new(r"^\[(.*)->(.*)]$").unwrap();
    let oct = Regex::new(r"^\[oct]$").unwrap();
    let bksp = Regex::new(r"^\[bksp]$").unwrap();

    let mut parsed: Vec<Op> = vec![];

    for instr in instructions {
        match instr {
            s if reg_press.is_match(s) => parsed.push(Op::Append(
                reg_press
                    .captures(instr)
                    .unwrap()
                    .get(1)
                    .map(|c| c.as_str())
                    .unwrap()
                    .parse::<i32>()
                    .unwrap(),
            )),

            s if multiply.is_match(s) => parsed.push(Op::Multiply(
                multiply
                    .captures(instr)
                    .unwrap()
                    .get(1)
                    .map(|c| c.as_str())
                    .unwrap()
                    .parse::<i32>()
                    .unwrap(),
            )),

            s if divide.is_match(s) => parsed.push(Op::Divide(
                divide
                    .captures(instr)
                    .unwrap()
                    .get(1)
                    .map(|c| c.as_str())
                    .unwrap()
                    .parse::<i32>()
                    .unwrap(),
            )),

            s if replace.is_match(s) => {
                let to_remove = replace
                    .captures(instr)
                    .unwrap()
                    .get(1)
                    .map(|c| c.as_str().parse::<i32>().unwrap())
                    .unwrap();
                let to_replace = replace
                    .captures(instr)
                    .unwrap()
                    .get(2)
                    .map(|c| c.as_str().parse::<i32>().unwrap())
                    .unwrap();

                parsed.push(Op::Replace {
                    target: to_remove,
                    replacement: to_replace,
                });
            }
            s if oct.is_match(s) => parsed.push(Op::Octalize),
            s if bksp.is_match(s) => parsed.push(Op::Backspace),
            _ => println!("Unknown format: {instr}"),
        }
    }
    parsed
}

pub fn solve(_input: &str) -> String {
    let instructions = _input.split(' ').collect::<Vec<&str>>();
    let parsed_instructions = parse_instructions(instructions);

    let mut all_nums: HashSet<i32> = HashSet::new();

    let mut queue: Vec<Engine> = vec![Engine { value: 0 }];

    while !queue.is_empty() {
        let curr = queue[0].clone();
        queue = queue[1..].to_vec();

        for button in parsed_instructions.iter() {
            let mut curr = curr.clone();
            curr.apply(button);
            if !all_nums.contains(&curr.value) {
                all_nums.insert(curr.value);
                queue.push(curr);
            };
        }
    }

    all_nums.iter().sum::<i32>().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE), "35332647");
    }
}
