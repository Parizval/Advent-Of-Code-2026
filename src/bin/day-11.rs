fn main() {
    let input = include_str!("../data/day-11.txt");

    let output1 = part1(input);
    // let output2 = part2(input);

    println!("Part 1: {:?}", output1);
    // println!("Part 1: {:?}", output2);
}

fn part1(input: &str) -> isize {
    let mut result = 2026;
    for line in input.lines() {
        let data = line.split_whitespace().collect::<Vec<&str>>();

        let num1 = data[2];
        let op = data[3];
        let num2 = data[4];

        if line.contains("if") {
            let compare = data[7];
            let value = data[8].parse::<isize>().unwrap();

            if compare == ">" {
                if result < value {
                    continue;
                }
            } else {
                if result > value {
                    continue;
                }
            }
        }

        if op == "+" {
            let number = num2.parse::<isize>().unwrap();
            result += number;
        } else {
            let number = num1.parse::<isize>().unwrap();
            result = number - result;
        }
    }

    result
}

fn part2(input: &str) -> isize {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day_11_part_1_basic_input() {
        let input = include_str!("../data/day-11-sample.txt");
        assert_eq!(part1(input), 3545);
    }

    #[test]
    fn test_day_11_part_1_main_input() {
        let input = include_str!("../data/day-11.txt");
        assert_eq!(part1(input), 72868401);
    }

    // #[test]
    // fn test_day_11_part_2_basic_input() {
    //     let input = include_str!("../data/day-11-sample.txt");
    //     assert_eq!(part2(input), 40);
    // }

    //     #[test]
    //     fn test_day_11_part_2_main_input() {
    //         let input = include_str!("../data/day-07.txt");
    //         assert_eq!(part2(input), 39690633);
    //     }
}
