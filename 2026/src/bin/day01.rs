use std::collections::HashMap;

fn parse(input: &str) -> Vec<&str> {
    input.lines().collect()
}

fn common(lines: &[&str]) -> Vec<(i32, i32)> {
    let nums: Vec<i32> = lines
        .iter()
        .map(|item| item.parse::<i32>().expect("Non int in list"))
        .collect();

    let mut counts: HashMap<i32, i32> = HashMap::new();

    for num in nums {
        counts.entry(num).and_modify(|v| *v += 1).or_insert(1);
    }

    let mut sorted: Vec<(i32, i32)> = counts.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1));
    sorted
}

fn part1(lines: &[&str]) -> i32 {
    let sorted = common(lines);

    sorted[0].0 * sorted[1].0 * sorted[2].0
}

fn part2(lines: &[&str]) -> i32 {
    let sorted = common(lines);
    let length = sorted.len();
    sorted[length - 1].0 * sorted[length - 2].0 * sorted[length - 3].0
}

fn main() {
    let input = common::input(2026, 1);
    let lines = parse(&input);
    println!("part 1: {}", part1(&lines));
    println!("part 2: {}", part2(&lines));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 193050);
    }
}
