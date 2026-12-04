use std::collections::HashMap;

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn run() {
    let input = std::fs::read_to_string("./assets/instructions.txt").unwrap();

    part_1(&input);
    part_2(&input);

    println!();
}

fn part_1(input: &str) {
    let mut distance = 0;
    let mut current_index = 0;

    for instruction in input.chars() {
        for (i, _) in WAYPOINTS.iter().enumerate() {
            if instruction == WAYPOINTS[current_index] {
                distance += if i == 0 { WAYPOINTS.len() } else { i };

                break;
            }

            current_index = (current_index + 1) % WAYPOINTS.len();
        }
    }

    println!("Distance: {}", distance);
}

fn part_2(input: &str) {
    let mut distance = 0;
    let mut counts: HashMap<char, u32> = HashMap::new();

    input.chars().filter(|w| *w != '\n').for_each(|w| {
        let frequency = counts.entry(w).or_insert(0);
        *frequency += 1;
    });

    let compact_sorted_input: Vec<(char, u32)> = WAYPOINTS
        .iter()
        .map(|w| (*w, *counts.get(w).unwrap_or(&0)))
        .collect();

    for (waypoint, count) in compact_sorted_input.iter() {
        if *count == 0 {
            distance -= 1;

            continue;
        }

        distance += count * 6;

        if *waypoint != 'r' {
            distance -= 1;
        }
    }

    println!("Distance (rearranged): {}", distance);
}
