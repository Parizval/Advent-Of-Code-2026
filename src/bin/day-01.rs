use std::collections::HashMap;

fn main() {
    let input = include_str!("../data/day-01.txt");

    let output1 = part1(input);
    let output2 = part2(input);

    dbg!("Part 1: ", output1);
    dbg!("Part 2: ", output2);
}

fn part1(input: &str) -> usize {
    let mut result = 1;

    let mut data: HashMap<usize, usize> = HashMap::new();

    for i in input.lines() {
        let num = i.parse::<usize>().unwrap();

        if let Some(x) = data.get_mut(&num) {
            *x += 1;
        } else {
            data.insert(num, 1);
        }
    }

    let mut sorted: Vec<_> = data.iter().collect();

    sorted.sort_by_key(|a| a.1);

    for (key, _) in sorted.iter().rev().take(3) {
        result *= **key;
    }

    result
}

fn part2(input: &str) -> usize {
    let mut result = 1;

    let mut data: HashMap<usize, usize> = HashMap::new();

    for i in input.lines() {
        let num = i.parse::<usize>().unwrap();

        if let Some(x) = data.get_mut(&num) {
            *x += 1;
        } else {
            data.insert(num, 1);
        }
    }

    let mut sorted: Vec<_> = data.iter().collect();

    sorted.sort_by_key(|a| a.1);

    for (key, _) in sorted.iter().take(3) {
        result *= **key;
    }

    result
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_01_part_1_basic_input() {
        let input = include_str!("../data/day-01-sample.txt");
        assert_eq!(part1(input), 186276);
    }

    #[test]
    fn test_day_02_part_1_main_input() {
        let input = include_str!("../data/day-01.txt");
        assert_eq!(part1(input), 138371296);
    }

    #[test]
    fn test_day_01_part_2_basic_input() {
        let input = include_str!("../data/day-01-sample.txt");
        assert_eq!(part2(input), 193050);
    }

    #[test]
    fn test_day_01_part_2_main_input() {
        let input = include_str!("../data/day-01.txt");
        assert_eq!(part2(input), 445611491);
    }
}
