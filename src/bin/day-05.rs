use itertools::{Itertools, repeat_n};
use std::collections::HashSet;

fn main() {
    let input = include_str!("../data/day-05.txt");

    let output1 = part1(input);
    let output2 = part2(input);

    dbg!("Part 1: ", output1);
    dbg!("Part 1: ", output2);
}

fn part1(input: &str) -> usize {
    let mut result: HashSet<usize> = HashSet::new();

    if let Some(data) = input.lines().next() {
        let data: Vec<_> = data
            .split_whitespace()
            .map(|x| x.trim_matches(&['[', ']']))
            .collect();
        println!("data: {:?}", data);

        for i in 1..4 {
            let perms = repeat_n(data.clone().into_iter(), i).multi_cartesian_product();

            // let perms = data.iter().permutations(i);
            for perm in perms {
                let output = calculate(perm.clone());
                if output != 0 && !result.contains(&output) {
                    println!("{:?}:: {}", perm, output);
                }

                result.insert(output);
            }
        }
    }

    result.iter().sum()
}

fn calculate(operations: Vec<&str>) -> usize {
    let mut result = 0;

    for op in operations {
        if op == "bksp" {
            result /= 10;
        } else if op == "oct" {
            result = format!("{result:o}").parse::<usize>().unwrap();
        } else if op.contains("->") {
            let transform = result.to_string();
            let parts: Vec<&str> = op.split("->").collect();
            result = transform.replace(parts[0], parts[1]).parse().unwrap();
        } else if op.contains("/") {
            let val = op.strip_prefix("/").unwrap().parse::<usize>().unwrap();
            result = result / val;
        } else if op.contains("*") {
            let val = op.strip_prefix("*").unwrap().parse::<usize>().unwrap();
            result = result * val;
        } else {
            let val = op.parse::<usize>().unwrap();
            if result == 0 {
                result = val;
            } else {
                let mut transform = result.to_string();
                transform.push_str(op);
                result = transform.parse::<usize>().unwrap();
            }
        }
    }

    result
}

fn part2(input: &str) -> usize {
    let buttons: Vec<&str> = input
        .lines()
        .next()
        .unwrap_or_default()
        .split_whitespace()
        .map(|x| x.trim_matches(&['[', ']']))
        .collect();

    let mut seen = HashSet::from([0usize]);
    let mut pending = vec![0usize];

    while let Some(current) = pending.pop() {
        for &button in &buttons {
            let display = current.to_string();
            let next = calculate_part2(vec![display.as_str(), button]);

            if seen.insert(next) {
                pending.push(next);
            }
        }
    }

    seen.into_iter().sum()
}

fn calculate_part2(operations: Vec<&str>) -> usize {
    let mut result = 0;

    for op in operations {
        let output;
        if op == "bksp" {
            output = result / 10;
        } else if op == "oct" {
            output = format!("{result:o}").parse::<usize>().unwrap();
        } else if op.contains("->") {
            let transform = result.to_string();
            let parts: Vec<&str> = op.split("->").collect();
            output = transform.replace(parts[0], parts[1]).parse().unwrap();
        } else if op.contains("/") {
            let val = op.strip_prefix("/").unwrap().parse::<usize>().unwrap();
            output = result / val;
        } else if op.contains("*") {
            let val = op.strip_prefix("*").unwrap().parse::<usize>().unwrap();
            output = result * val;
        } else {
            let val = op.parse::<usize>().unwrap();
            if result == 0 {
                output = val;
            } else {
                let mut transform = result.to_string();
                transform.push_str(op);
                output = transform.parse::<usize>().unwrap();
            }
        }

        if output < 10000 {
            result = output;
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_05_part_1_octal() {
        let input = 123;

        let output = format!("{input:o}").parse::<usize>().unwrap();

        assert_eq!(output, 173);
    }

    #[test]
    fn test_day_05_part_1_basic_input() {
        let input = include_str!("../data/day-05-sample.txt");
        assert_eq!(part1(input), 4268);
    }

    #[test]
    fn test_day_05_part_1_main_input() {
        let input = include_str!("../data/day-05.txt");
        assert_eq!(part1(input), 29137);
    }

    #[test]
    fn test_day_05_part_2_basic_input() {
        let input = include_str!("../data/day-05-sample.txt");
        assert_eq!(part2(input), 35332647);
    }

    #[test]
    fn test_day_05_part_2_main_input() {
        let input = include_str!("../data/day-05.txt");
        assert_eq!(part2(input), 39690633);
    }
}
