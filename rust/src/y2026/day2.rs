//! Solutions for day 2 of AOC 2026 in Rust.
//! https://adventofcode.com/2026/day/2
pub fn solve_part_1(input: &str) -> u32 {
    let mut tracker = WaypointTracker::default();
    for waypoint in input.trim().chars() {
        tracker.advance_to_waypoint(waypoint);
    }
    tracker.distance_travelled
}

#[derive(Default)]
struct WaypointTracker {
    current_state: u8,
    distance_travelled: u32,
}

impl WaypointTracker {
    fn advance_to_waypoint(&mut self, next_waypoint: char) {
        self.advance(WaypointTracker::waypoint_to_state(next_waypoint));
    }

    fn waypoint_to_state(waypoint: char) -> u8 {
        match waypoint {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("{waypoint} is not a valid waypoint!"),
        }
    }

    fn advance(&mut self, next_state: u8) {
        let steps = match (next_state + 6 - self.current_state) % 6 {
            0 => 6,
            n => n,
        };
        self.distance_travelled += u32::from(steps);
        self.current_state = next_state;
    }
}

/// the longest-distance instructions are the ones with all occurrences of roygbv repeated
/// in the order: rvbgyo.
/// Example:
/// groovyyoyo      (original)
/// 3316426515 = 36 (original distance)
/// rvgyyyoooo      (rearranged)
/// 6545665666 = 55 (optimised distance)
pub fn solve_part_2(input: &str) -> u32 {
    let rearranged_input: String = "rvbgyo"
        .chars()
        .flat_map(|colour| input.chars().filter(move |&c| c == colour))
        .collect();

    solve_part_1(&rearranged_input)
}
