use std::collections::HashMap;

/// Solving day 2 of 2026 AOC: https://adventofcode.com/2026/day/2
/// Specifically, part one.
pub fn solve_part_1(input: String) {
    let mut tracker = WaypointTracker::boot_up_tracker();
    let total_instructions = input.trim().len();
    for waypoint in input.trim().chars() {
        tracker.advance_to_waypoint(waypoint);
    }
    println!(
        "The stream of {total_instructions} waypoints covered a distance of:\n{}",
        tracker.distance_travelled
    );
}

struct WaypointTracker {
    current_state: u8,
    pub distance_travelled: u32,
}

impl WaypointTracker {
    pub fn boot_up_tracker() -> WaypointTracker {
        let start: u8 = 0;
        WaypointTracker {
            current_state: start,
            distance_travelled: 0,
        }
    }

    pub fn advance_to_waypoint(self: &mut Self, next_waypoint: char) {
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

    fn advance(self: &mut Self, next_state: u8) {
        let difference: i8 = next_state as i8 - self.current_state as i8;
        if difference > 0 {
            self.distance_travelled += difference as u32;
        } else {
            self.distance_travelled += (6 + difference) as u32;
        }

        self.current_state = next_state;
    }
}

/// Solving day 2 of 2026 AOC: https://adventofcode.com/2026/day/2
/// Specifically, part two.
/// the longest-distance instructions are the ones with all occurrences of roygbv repeated
/// in the order: rvbgyo.
/// Example:
/// groovyyoyo      (original)
/// 3316426515 = 36 (original distance)
/// rvgyyyoooo      (rearranged)
/// 6545665666 = 55 (optimised distance)
pub fn solve_part_2(input: String) {
    let mut histogram = HashMap::new();
    for waypoint in "roygbv".chars() {
        histogram.insert(waypoint, 0);
    }

    for char in input.trim().chars() {
        histogram.entry(char).and_modify(|e| *e += 1);
    }

    let mut rearranged_input = String::with_capacity(input.chars().count());
    for waypoint in "rvbgyo".chars() {
        let occurrences = *histogram.get(&waypoint).unwrap();
        rearranged_input.push_str(waypoint.to_string().repeat(occurrences).as_str());
    }

    solve_part_1(rearranged_input);
}
