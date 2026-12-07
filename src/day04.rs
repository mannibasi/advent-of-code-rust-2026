//! Day 4: reprinting damaged barcodes with the fewest printer instructions.

pub fn part1(input: &str) -> u64 {
    input.lines().map(fewest_instructions).sum()
}

pub fn part2(input: &str) -> u64 {
    let whole_barcode: String = input.lines().collect();
    fewest_instructions(&whole_barcode)
}

/// The fewest printer instructions that reproduce `barcode`: the length of the
/// shortest pattern that, repeated from the start, matches every colour. The last
/// repetition may be cut short, and `?` stands for whichever colour makes the
/// pattern shortest.
fn fewest_instructions(barcode: &str) -> u64 {
    let colours: Vec<char> = barcode.chars().collect();
    (1..=colours.len())
        .find(|&pattern_length| {
            (0..pattern_length).all(|offset| agree_on_one_colour(&colours, offset, pattern_length))
        })
        .unwrap_or(0) as u64
}

/// Whether the positions `offset`, `offset + pattern_length`, `offset + 2 * pattern_length`, ...
/// could all be the same colour, treating `?` as a wildcard.
fn agree_on_one_colour(colours: &[char], offset: usize, pattern_length: usize) -> bool {
    let mut known = colours[offset..]
        .iter()
        .step_by(pattern_length)
        .filter(|&&colour| colour != '?');
    match known.next() {
        None => true,
        Some(first) => known.all(|colour| colour == first),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART1_EXAMPLE: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

    const PART2_EXAMPLE: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

    #[test]
    fn fewest_instructions_for_a_repeating_pattern() {
        assert_eq!(fewest_instructions("rgbrgbrgbr"), 3);
    }

    #[test]
    fn fewest_instructions_lets_a_question_mark_be_any_colour() {
        assert_eq!(fewest_instructions("?rv"), 2);
    }

    #[test]
    fn fewest_instructions_for_an_empty_barcode_is_zero() {
        assert_eq!(fewest_instructions(""), 0);
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(PART1_EXAMPLE), 16);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(PART2_EXAMPLE), 16);
    }
}
