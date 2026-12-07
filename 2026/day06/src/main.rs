mod part1;
mod part2;

fn main() {
    common::run(env!("CARGO_MANIFEST_DIR"), part1::solve, part2::solve);
}
