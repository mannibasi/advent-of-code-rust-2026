//! Day 3: counting squares of trees on a map.

pub fn part1(input: &str) -> u64 {
    Map::parse(input).count_squares()
}

pub fn part2(input: &str) -> u64 {
    let _ = input;
    0 // TODO: solve part 2
}

/// The map as rows of cells, `true` where there is a tree.
struct Map {
    cells: Vec<Vec<bool>>,
}

impl Map {
    fn parse(input: &str) -> Map {
        let cells = input
            .lines()
            .map(|line| line.chars().map(|c| c == '#').collect())
            .collect();
        Map { cells }
    }

    fn is_tree(&self, row: usize, col: usize) -> bool {
        self.cells[row][col]
    }

    fn height(&self) -> usize {
        self.cells.len()
    }

    fn width(&self) -> usize {
        self.cells[0].len()
    }

    /// Whether the four cells `side` apart, starting at (`top`, `left`), are all trees.
    fn has_square(&self, top: usize, left: usize, side: usize) -> bool {
        let (bottom, right) = (top + side, left + side);
        self.is_tree(top, left)
            && self.is_tree(top, right)
            && self.is_tree(bottom, left)
            && self.is_tree(bottom, right)
    }

    /// How many squares of the given side fit on the map with trees at all four corners.
    fn count_squares_of_side(&self, side: usize) -> u64 {
        let mut count = 0;
        for top in 0..self.height() - side {
            for left in 0..self.width() - side {
                if self.has_square(top, left, side) {
                    count += 1;
                }
            }
        }
        count
    }

    /// How many squares of trees there are on the map, of any side.
    fn count_squares(&self) -> u64 {
        let largest_side = self.height().min(self.width()) - 1;
        (1..=largest_side)
            .map(|side| self.count_squares_of_side(side))
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_tree_tells_a_tree_from_the_ground() {
        let map = Map::parse("#.\n.#\n");
        assert!(map.is_tree(0, 0));
        assert!(!map.is_tree(0, 1));
    }

    #[test]
    fn map_knows_its_height_and_width() {
        let map = Map::parse("...\n...\n");
        assert_eq!(map.height(), 2);
        assert_eq!(map.width(), 3);
    }

    #[test]
    fn has_square_checks_the_four_corners_are_trees() {
        let map = Map::parse("\
#...#
.....
.....
.....
#...#
");
        assert!(map.has_square(0, 0, 4));
        assert!(!map.has_square(0, 0, 3));
    }

    #[test]
    fn count_squares_of_side_scans_every_position() {
        // The four small squares of the five-squares example.
        let map = Map::parse("\
#.#.#
.....
#.#.#
.....
#.#.#
");
        assert_eq!(map.count_squares_of_side(2), 4);
    }

    // Acceptance tests: the number of squares of trees (#) on each example map.

    #[test]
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
