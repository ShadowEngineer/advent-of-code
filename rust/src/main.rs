use std::fs;

fn main() {
    let input_file_path = "./events/2026/day-1/input.txt";
    let input = fs::read_to_string(input_file_path).unwrap();
    let trimmed = input.trim();
    let mut occurrences: Vec<usize> = vec![0; 1000];
    for number_as_str in trimmed.split("\n") {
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
    find_most_common(&item_ids, false);
    item_ids.reverse();
    find_most_common(&item_ids, true);
}

fn find_most_common(items: &Vec<(usize, &usize)>, lowest: bool) {
    let first = items[0].0;
    let second = items[1].0;
    let third = items[2].0;
    let word = if lowest { "Lowest" } else { "Highest" };
    println!("{word} 3: \n1. {first}\n2. {second}\n3. {third}");
    let answer = first * second * third;
    println!("Answer: {answer}");
}
