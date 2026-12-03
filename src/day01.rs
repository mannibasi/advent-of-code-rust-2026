pub fn part1(input: &str) -> u64 {
    let numbers = parse_input(input);
    product(&top_three(&numbers))
}

fn parse_line(line: &str) -> u64 {
    line.parse().unwrap()
}

fn parse_input(input: &str) -> Vec<u64> {
    input.lines().map(parse_line).collect()
}

fn count_of(numbers: &[u64], wanted: u64) -> usize {
    numbers.iter().filter(|&&n| n == wanted).count()
}

fn top_three(numbers: &[u64]) -> Vec<u64> {
    let mut distinct = numbers.to_vec();
    distinct.sort_unstable();
    distinct.dedup();
    distinct.sort_by_key(|&n| std::cmp::Reverse(count_of(numbers, n)));
    distinct.truncate(3);
    distinct
}

fn product(numbers: &[u64]) -> u64 {
    numbers.iter().product()
}

pub fn part2(input: &str) -> u64 {
    let _ = input;
    0 // TODO: solve part 2
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example input from the puzzle description here.
    const EXAMPLE: &str = "\
57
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
76
";

    // Acceptance test: the product of the three most common numbers.
    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn parses_one_line() {
        assert_eq!(parse_line("57"), 57);
    }

    #[test]
    fn parses_all_lines_into_a_vec() {
        assert_eq!(parse_input("57\n55\n76\n"), vec![57, 55, 76]);
    }

    #[test]
    fn counts_how_often_one_number_appears() {
        assert_eq!(count_of(&[57, 57, 43], 57), 2);
    }

    #[test]
    fn finds_the_three_most_common_numbers() {
        // 57 appears 4 times, 43 three times, 76 twice, 55 once.
        let numbers = [55, 57, 43, 76, 57, 43, 57, 76, 43, 57];
        assert_eq!(top_three(&numbers), vec![57, 43, 76]);
    }

    #[test]
    fn multiplies_a_list_of_numbers() {
        assert_eq!(product(&[76, 57, 43]), 186276);
    }

    #[test]
    #[ignore]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
