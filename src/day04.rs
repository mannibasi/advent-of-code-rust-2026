//! Day 4.

pub fn part1(input: &str) -> u64 {
    input.lines().map(count_colours_in_sequence).sum()
}

pub fn part2(input: &str) -> u64 {
    let _ = input;
    0 // TODO: solve part 2
}

/// The length of the shortest pattern that, repeated from the start, produces the
/// whole sequence. The last repetition may be cut short, and `?` can stand for
/// whichever colour makes the pattern shortest.
fn count_colours_in_sequence(sequence: &str) -> u64 {
    let colours: Vec<char> = sequence.chars().collect();
    (1..=colours.len())
        .find(|&period| (0..period).all(|offset| agree_on_one_colour(&colours, offset, period)))
        .unwrap_or(0) as u64
}

/// Whether the positions `offset`, `offset + period`, `offset + 2 * period`, ...
/// could all be the same colour, treating `?` as a wildcard.
fn agree_on_one_colour(colours: &[char], offset: usize, period: usize) -> bool {
    let mut known = colours[offset..]
        .iter()
        .step_by(period)
        .filter(|&&colour| colour != '?');
    match known.next() {
        None => true,
        Some(first) => known.all(|colour| colour == first),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 16);
    }

    #[test]
    fn count_colours_in_sequence_rgb_repeated() {
        assert_eq!(count_colours_in_sequence("rgbrgbrgbr"), 3);
    }

    #[test]
    fn count_colours_in_sequence_with_question_mark() {
        assert_eq!(count_colours_in_sequence("?rv"), 2);
    }

    #[test]
    fn count_colours_in_sequence_mostly_question_marks() {
        assert_eq!(count_colours_in_sequence("o??v???y"), 5);
    }

    #[test]
    fn count_colours_in_sequence_question_marks_at_both_ends() {
        assert_eq!(count_colours_in_sequence("??bg?v??"), 4);
    }

    #[test]
    fn count_colours_in_sequence_single_known_colour() {
        assert_eq!(count_colours_in_sequence("??b?????"), 1);
    }

    #[test]
    fn count_colours_in_sequence_all_question_marks() {
        assert_eq!(count_colours_in_sequence("???"), 1);
    }

    #[test]
    #[ignore]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
