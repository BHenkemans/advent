fn parse(input: &str) -> Vec<&str> {
    input.lines().collect()
}

fn part1(lines: &[&str]) -> usize {
    todo!()
}

fn part2(lines: &[&str]) -> usize {
    todo!()
}

fn main() {
    let input = common::input(__YEAR__, __DAY__);
    let lines = parse(&input);
    println!("part 1: {}", part1(&lines));
    println!("part 2: {}", part2(&lines));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 0);
    }
}
