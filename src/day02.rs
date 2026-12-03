/// Waypoints repeat in a cycle of six colours: r o y g b v.
const CYCLE: u64 = 6;
/// The robot starts on the first red waypoint.
const START: char = 'r';

pub fn part1(input: &str) -> u64 {
    total_distance(input.trim())
}

pub fn part2(input: &str) -> u64 {
    best_distance(input.trim())
}

fn position(colour: char) -> u64 {
    match colour {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        other => panic!("unknown colour {other:?}"),
    }
}

fn distance(from: char, to: char) -> u64 {
    let steps = (position(to) + CYCLE - position(from)) % CYCLE;
    if steps == 0 {
        CYCLE
    } else {
        steps
    }
}

fn total_distance(program: &str) -> u64 {
    let mut at = START;
    let mut total = 0;
    for next in program.chars() {
        total += distance(at, next);
        at = next;
    }
    total
}

/// Rearrange the program so that each step goes to the farthest remaining colour.
fn best_route(program: &str) -> String {
    let mut remaining: Vec<char> = program.chars().collect();
    let mut route = String::new();
    let mut at = START;
    while !remaining.is_empty() {
        let (index, &next) = remaining
            .iter()
            .enumerate()
            .max_by_key(|&(_, &colour)| distance(at, colour))
            .unwrap();
        route.push(next);
        remaining.swap_remove(index);
        at = next;
    }
    route
}

fn best_distance(program: &str) -> u64 {
    total_distance(&best_route(program))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Acceptance test: total distance travelled by the program.
    #[test]
    fn part1_example() {
        assert_eq!(part1("obbvb"), 16);
    }

    #[test]
    fn part1_full_lap_then_one_step_each() {
        assert_eq!(part1("roygbv"), 11);
    }

    #[test]
    fn part1_every_step_wraps_around() {
        assert_eq!(part1("vbgyor"), 30);
    }

    #[test]
    fn part1_same_colour_six_times() {
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn part1_ignores_the_trailing_newline_of_the_input_file() {
        assert_eq!(part1("obbvb\n"), 16);
    }

    #[test]
    fn position_of_a_colour_in_the_cycle() {
        assert_eq!(position('o'), 1);
    }

    #[test]
    fn distance_to_a_colour_further_along_the_cycle() {
        assert_eq!(distance('o', 'b'), 3);
    }

    #[test]
    fn distance_wraps_around_to_the_next_cycle() {
        assert_eq!(distance('v', 'r'), 1);
    }

    #[test]
    fn distance_to_the_same_colour_is_a_full_lap() {
        assert_eq!(distance('r', 'r'), 6);
    }

    #[test]
    fn total_distance_walks_a_whole_program_from_the_first_red() {
        assert_eq!(total_distance("obbvb"), 16);
    }

    #[test]
    fn best_route_rearranges_the_example_as_the_puzzle_describes() {
        assert_eq!(best_route("vrvbvg"), "rvvvbg");
    }

    #[test]
    fn best_distance_of_a_pair_already_in_the_better_order() {
        // "rb" walks 6 + 4 = 10, "br" walks 4 + 2 = 6.
        assert_eq!(best_distance("rb"), 10);
    }

    #[test]
    fn best_distance_rearranges_a_pair_given_in_the_worse_order() {
        assert_eq!(best_distance("br"), 10);
    }

    // Acceptance test: the longest total distance any rearrangement of the
    // program can travel. vrvbvg rearranged as rvvvbg goes 33.
    #[test]
    fn part2_example() {
        assert_eq!(part2("vrvbvg"), 33);
    }

    #[test]
    fn part2_mixed_bag_of_repeats() {
        assert_eq!(part2("groovyyoyo"), 55);
    }

    #[test]
    fn part2_three_of_every_colour() {
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
