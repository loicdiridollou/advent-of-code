use std::{fs, path::Path, time::Instant};

/// Reads `input.txt` from the day's directory, runs both parts and prints
/// the results with timings. A part that isn't solved yet returns an empty string.
pub fn run(manifest_dir: &str, part1: fn(&str) -> String, part2: fn(&str) -> String) {
    let path = Path::new(manifest_dir).join("input.txt");
    let input = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("could not read {}: {e}", path.display()));
    let input = input.trim_end();

    for (name, f) in [("Part 1", part1), ("Part 2", part2)] {
        let start = Instant::now();
        let answer = f(input);
        let elapsed = start.elapsed();
        if answer.is_empty() {
            println!("{name}: (not solved yet)");
        } else {
            println!("{name}: {answer}  [{elapsed:?}]");
        }
    }
}
