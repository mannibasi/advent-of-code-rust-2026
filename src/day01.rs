use std::cmp::Reverse;
use std::collections::HashMap;

pub fn part1(input: &str) -> u64 {
    let numbers = parse_input(input);
    top_three(&numbers).iter().product()
}

pub fn part2(input: &str) -> u64 {
    let numbers = parse_input(input);
    bottom_three(&numbers).iter().product()
}

fn parse_input(input: &str) -> Vec<u64> {
    input.lines().map(|line| line.parse().unwrap()).collect()
}

fn counts(numbers: &[u64]) -> HashMap<u64, usize> {
    let mut counts = HashMap::new();
    for &n in numbers {
        *counts.entry(n).or_default() += 1;
    }
    counts
}

/// The first three distinct numbers when sorted by `key(number, count)`.
///
/// The puzzle does not say how to break ties between equally common numbers,
/// so the callers break them by smaller number first to keep the result
/// deterministic.
fn three_by<K: Ord>(numbers: &[u64], key: impl Fn(u64, usize) -> K) -> Vec<u64> {
    let mut by_count: Vec<(u64, usize)> = counts(numbers).into_iter().collect();
    by_count.sort_by_key(|&(n, count)| key(n, count));
    by_count.iter().take(3).map(|&(n, _)| n).collect()
}

fn top_three(numbers: &[u64]) -> Vec<u64> {
    three_by(numbers, |n, count| (Reverse(count), n))
}

fn bottom_three(numbers: &[u64]) -> Vec<u64> {
    three_by(numbers, |n, count| (count, n))
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn parses_all_lines_into_a_vec() {
        assert_eq!(parse_input("57\n55\n76\n"), vec![57, 55, 76]);
    }

    #[test]
    fn counts_how_often_each_number_appears() {
        let counts = counts(&[57, 43, 57]);
        assert_eq!(counts[&57], 2);
        assert_eq!(counts[&43], 1);
        assert_eq!(counts.len(), 2);
    }

    #[test]
    fn top_three_finds_the_most_common_numbers() {
        // 57 appears 4 times, 43 three times, 76 twice, 55 once.
        let numbers = [55, 57, 43, 76, 57, 43, 57, 76, 43, 57];
        assert_eq!(top_three(&numbers), vec![57, 43, 76]);
    }

    // The puzzle doesn't specify a tie-break; smaller number first is our
    // choice, so that the result doesn't depend on HashMap iteration order.
    #[test]
    fn top_three_breaks_ties_by_smaller_number_first() {
        // 76 and 43 both appear twice, 57 once.
        let numbers = [76, 43, 76, 43, 57];
        assert_eq!(top_three(&numbers), vec![43, 76, 57]);
    }

    #[test]
    fn bottom_three_finds_the_least_common_numbers() {
        // 57 appears 4 times, 43 three times, 76 twice, 55 once.
        let numbers = [55, 57, 43, 76, 57, 43, 57, 76, 43, 57];
        assert_eq!(bottom_three(&numbers), vec![55, 76, 43]);
    }

    #[test]
    fn bottom_three_breaks_ties_by_smaller_number_first() {
        // 76 and 43 both appear once, 57 twice.
        let numbers = [76, 43, 57, 57];
        assert_eq!(bottom_three(&numbers), vec![43, 76, 57]);
    }

    // Acceptance test: the product of the three least common numbers.
    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
