use std::collections::HashMap;

fn all_chars_equal(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => chars.all(|c| c == first),
        None => true,
    }
}

pub fn solve(_input: &str) -> String {
    let mut count = 0;
    for line in _input.lines() {
        if all_chars_equal(line) {
            count += 1;
            continue;
        }

        let mut works = true;

        for i in 1..line.len() {
            works = true;
            let mut map: HashMap<usize, char> = HashMap::new();
            for (idx, chr) in line.chars().enumerate() {
                if chr == '?' {
                    continue;
                }
                if map.contains_key(&(idx % i)) && map.get(&(idx % i)).unwrap() != &chr {
                    works = false;
                    break;
                }
                map.insert(idx % i, chr);
            }
            if works {
                count += i;
                break;
            }
        }
        if !works {
            count += line.len();
        }
    }

    count.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE), "16");
    }
}
