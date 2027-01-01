//! Solutions for day 1 of AOC 2026 in Rust.
//! https://adventofcode.com/2026/day/1

pub fn solve_both(input: &str) -> (usize, usize) {
    // part 1
    let mut occurrences: Vec<usize> = vec![0; 1000];
    for number_as_str in input.trim().lines() {
        let number: usize = number_as_str.parse().unwrap();
        occurrences[number] += 1;
    }

    let mut item_ids: Vec<_> = occurrences
        .iter()
        .enumerate()
        .filter(|(_, value)| **value > 0)
        .collect();

    println!("Total items: {}", item_ids.len());
    item_ids.sort_by(|(_, value1), (_, value2)| value1.cmp(value2));
    item_ids.reverse();
    let part1_solution = get_top3_multiplied(&item_ids);

    // part 2
    item_ids.reverse();
    let part2_solution = get_top3_multiplied(&item_ids);

    (part1_solution, part2_solution)
}

fn get_top3_multiplied(items: &[(usize, &usize)]) -> usize {
    let first = items[0].0;
    let second = items[1].0;
    let third = items[2].0;
    let answer = first * second * third;
    answer
}
