use std::collections::HashMap;

pub fn solve(_input: &str) -> String {
    let mut count = 0;

    let new_input = _input.replace("\n", "");

    for i in 1..new_input.len() {
        let mut works = true;
        let mut map: HashMap<usize, char> = HashMap::new();
        for (idx, chr) in new_input.chars().enumerate() {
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

    count.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE), "16");
    }
}
