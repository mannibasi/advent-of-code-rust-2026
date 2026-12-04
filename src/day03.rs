//! Day 3: counting squares of trees on a map.

pub fn part1(input: &str) -> u64 {
    let _ = input;
    0 // TODO: solve part 1
}

pub fn part2(input: &str) -> u64 {
    let _ = input;
    0 // TODO: solve part 2
}

#[cfg(test)]
mod tests {
    use super::*;

    // Acceptance tests: the number of squares of trees (#) on each example map.

    #[test]
    #[ignore]
    fn one_square_with_corners_at_the_map_edges() {
        let map = "\
#...#
.....
.....
.....
#...#
";
        assert_eq!(part1(map), 1);
    }

    #[test]
    #[ignore]
    fn one_square_away_from_the_map_edges() {
        let map = "\
.#..#
.....
.....
.#..#
.....
";
        assert_eq!(part1(map), 1);
    }

    #[test]
    #[ignore]
    fn one_square_of_four_adjacent_trees() {
        let map = "\
.....
.....
.##..
.##..
.....
";
        assert_eq!(part1(map), 1);
    }

    #[test]
    #[ignore]
    fn one_square_hidden_among_many_trees() {
        let map = "\
#.###
.##.#
##.##
.#.#.
.##.#
";
        assert_eq!(part1(map), 1);
    }

    #[test]
    #[ignore]
    fn two_squares_one_inside_the_other() {
        let map = "\
#..#
.##.
.##.
#..#
";
        assert_eq!(part1(map), 2);
    }

    #[test]
    #[ignore]
    fn two_squares_sharing_a_corner() {
        let map = "\
#...#
.....
..#.#
.....
#.#.#
";
        assert_eq!(part1(map), 2);
    }

    #[test]
    #[ignore]
    fn two_squares_overlapping() {
        let map = "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
";
        assert_eq!(part1(map), 2);
    }

    #[test]
    #[ignore]
    fn two_small_squares_with_stray_trees() {
        let map = "\
.##..
.##.#
.....
#.##.
..##.
";
        assert_eq!(part1(map), 2);
    }

    #[test]
    #[ignore]
    fn five_squares_four_small_and_one_large() {
        let map = "\
#.#.#
.....
#.#.#
.....
#.#.#
";
        assert_eq!(part1(map), 5);
    }

    #[test]
    #[ignore]
    fn thirty_squares_when_every_cell_is_a_tree() {
        let map = "\
#####
#####
#####
#####
#####
";
        assert_eq!(part1(map), 30);
    }
}
