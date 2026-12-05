//! Day 3: counting squares of trees on a map.

pub fn part1(input: &str) -> u64 {
    Map::parse(input).count_upright_squares()
}

pub fn part2(input: &str) -> u64 {
    Map::parse(input).count_all_squares()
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

    /// Whether the square whose first edge runs from (`row`, `col`) `down` rows and
    /// `right` columns has trees at all four corners. Each later edge is the
    /// previous one turned a quarter clockwise.
    fn has_square_with_edge(&self, row: usize, col: usize, down: usize, right: usize) -> bool {
        self.is_tree(row, col)
            && self.is_tree(row + down, col + right)
            && self.is_tree(row + down + right, col + right - down)
            && self.is_tree(row + right, col - down)
    }

    /// The furthest apart two corners of a square can be on this map.
    fn largest_span(&self) -> usize {
        self.height().min(self.width()) - 1
    }

    /// How many squares with the given first edge have trees at all four corners.
    /// The edge must fit on the map: `down + right` is at most `largest_span()`.
    fn count_squares_with_edge(&self, down: usize, right: usize) -> u64 {
        // The lowest corner is `down + right` rows below the first; the leftmost
        // is `down` columns to its left and the rightmost `right` to its right.
        let mut count = 0;
        for row in 0..self.height() - (down + right) {
            for col in down..self.width() - right {
                if self.has_square_with_edge(row, col, down, right) {
                    count += 1;
                }
            }
        }
        count
    }

    /// How many upright squares of trees there are on the map, of any side.
    fn count_upright_squares(&self) -> u64 {
        let mut count = 0;
        for side in 1..=self.largest_span() {
            count += self.count_squares_with_edge(0, side);
        }
        count
    }

    /// How many squares of trees there are on the map, upright or tilted.
    fn count_all_squares(&self) -> u64 {
        // A square whose first edge goes `down` and `right` spans `down + right`
        // rows and columns, so that is what has to fit on the map. Every square is
        // counted once, from its top corner with the edge that goes right.
        let largest_span = self.largest_span();
        let mut count = 0;
        for right in 1..=largest_span {
            for down in 0..=largest_span - right {
                count += self.count_squares_with_edge(down, right);
            }
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_tree_tells_a_tree_from_the_ground() {
        // Positions are (row, col): the only tree is in the top row, second column.
        let map = Map::parse(".#\n..\n");
        assert!(map.is_tree(0, 1));
        assert!(!map.is_tree(1, 0));
    }

    // Every example map is square, so this is the only test that would catch
    // height and width being swapped.
    #[test]
    fn map_knows_its_height_and_width() {
        let map = Map::parse("...\n...\n");
        assert_eq!(map.height(), 2);
        assert_eq!(map.width(), 3);
    }

    #[test]
    fn has_square_with_edge_recognises_a_tilted_square() {
        let map = Map::parse(
            "\
..#..
.....
#...#
.....
..#..
",
        );
        // From the top corner at (0, 2), the first edge goes 2 down and 2 right.
        assert!(map.has_square_with_edge(0, 2, 2, 2));
        assert!(!map.has_square_with_edge(0, 2, 2, 1));
    }

    #[test]
    fn count_squares_with_edge_scans_every_corner_where_the_square_fits() {
        // The four small squares of the tilted lattice all have an edge
        // going 1 down and 2 right.
        let map = Map::parse(
            "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
",
        );
        assert_eq!(map.count_squares_with_edge(1, 2), 4);
    }

    // Acceptance tests for part 1: the number of upright squares of trees (#) on each example map.

    #[test]
    fn part1_one_square_with_corners_at_the_map_edges() {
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
    fn part1_one_square_away_from_the_map_edges() {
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
    fn part1_one_square_of_four_adjacent_trees() {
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
    fn part1_one_square_hidden_among_many_trees() {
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
    fn part1_two_squares_one_inside_the_other() {
        let map = "\
#..#
.##.
.##.
#..#
";
        assert_eq!(part1(map), 2);
    }

    #[test]
    fn part1_two_squares_sharing_a_corner() {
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
    fn part1_two_squares_overlapping() {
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
    fn part1_two_small_squares_with_stray_trees() {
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
    fn part1_five_squares_four_small_and_one_large() {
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
    fn part1_thirty_squares_when_every_cell_is_a_tree() {
        let map = "\
#####
#####
#####
#####
#####
";
        assert_eq!(part1(map), 30);
    }

    // Acceptance tests for part 2: squares may now be tilted as well as upright.

    #[test]
    fn part2_one_upright_square_with_corners_at_the_map_edges() {
        let map = "\
#...#
.....
.....
.....
#...#
";
        assert_eq!(part2(map), 1);
    }

    #[test]
    fn part2_one_tilted_square() {
        let map = "\
.#...
....#
.....
#....
...#.
";
        assert_eq!(part2(map), 1);
    }

    #[test]
    fn part2_one_diamond_square() {
        let map = "\
..#..
.....
#...#
.....
..#..
";
        assert_eq!(part2(map), 1);
    }

    #[test]
    fn part2_one_large_tilted_square() {
        let map = "\
....#..
.......
#......
.......
......#
.......
..#....
";
        assert_eq!(part2(map), 1);
    }

    #[test]
    fn part2_six_squares_in_an_upright_lattice_of_nine_trees() {
        let map = "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
";
        assert_eq!(part2(map), 6);
    }

    #[test]
    fn part2_six_squares_in_a_tilted_lattice_of_nine_trees() {
        let map = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
";
        assert_eq!(part2(map), 6);
    }

    #[test]
    fn part2_five_squares_hidden_among_many_trees() {
        let map = "\
#.###
.##.#
##.##
.#.#.
.##.#
";
        assert_eq!(part2(map), 5);
    }

    #[test]
    fn part2_every_cell_a_tree_on_a_seven_by_seven_map() {
        let map = "\
#######
#######
#######
#######
#######
#######
#######
";
        assert_eq!(part2(map), 196);
    }
}
