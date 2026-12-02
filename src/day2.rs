use std::collections::HashMap;

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn run() {
    let input = std::fs::read_to_string("./assets/instructions.txt").unwrap();

    part_1(&input);
    println!();
    part_2(&input);
}

fn part_1(input: &str) {
    let mut distance = 0;
    let mut current_index = 0;

    for instruction in input.chars() {
        for (i, _) in WAYPOINTS.iter().enumerate() {
            if instruction == WAYPOINTS[current_index] {
                distance = if i == 0 {
                    distance + WAYPOINTS.len()
                } else {
                    distance + i
                };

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

    input.chars().for_each(|w| {
        if w != '\n' {
            let frequency = counts.entry(w).or_insert(0);
            *frequency += 1;
        }
    });

    let sorted_input: Vec<(char, u32)> = WAYPOINTS
        .iter()
        .map(|w| {
            let count = counts.get(w).unwrap_or(&0);

            (*w, *count)
        })
        .collect();

    println!("{:?}", sorted_input);

    for (waypoint, count) in sorted_input.iter() {
        if *waypoint == 'r' {
            distance += count * 6;
        } else if *count == 0 {
            distance -= 1;
        } else {
            distance += 5;
            distance += (count - 1) * 6;
        }
    }

    // attempt 2
    // NOTE: this is nearly correct, I just had an off by one error (forgot to subtract 1 somewhere)
    // ;_; Obviously this approach became quite hideous
    //
    // let mut target_waypoint_idx: usize = 0;
    // let mut curr_waypoint_idx = 0;

    // let mut remaining_waypoints: Vec<char> = counts.keys().copied().collect();
    //while !remaining_waypoints.is_empty() {

    // let mut current_waypoint = WAYPOINTS[curr_waypoint_idx];
    // print!("@{} ", current_waypoint);
    //
    // if !remaining_waypoints.contains(&current_waypoint) {
    //     loop {
    //         let next_waypoint = WAYPOINTS[target_waypoint_idx];
    //
    //         if remaining_waypoints.contains(&next_waypoint) {
    //             current_waypoint = next_waypoint;
    //             print!("-> {} ", current_waypoint);
    //             break;
    //         }
    //
    //         if remaining_waypoints.is_empty() {
    //             break;
    //         };
    //
    //         target_waypoint_idx = target_waypoint_idx
    //             .wrapping_sub(1)
    //             .clamp(0, WAYPOINTS.len() - 1);
    //     }
    // }
    //
    // while counts[&current_waypoint] > 0 {
    //     let add;
    //
    //     if curr_waypoint_idx == target_waypoint_idx {
    //         add = WAYPOINTS.len();
    //     } else {
    //         add = target_waypoint_idx.wrapping_sub(curr_waypoint_idx).clamp(0, WAYPOINTS.len() - 1);
    //         curr_waypoint_idx = target_waypoint_idx;
    //     };
    //
    //     distance += add;
    //
    //     print!("+{} ", add);
    //
    //     let frequency = counts.entry(current_waypoint).or_insert(0);
    //     *frequency -= 1;
    // }
    //
    // remaining_waypoints.retain(|w| *w != current_waypoint);
    //
    // target_waypoint_idx = target_waypoint_idx
    //     .wrapping_sub(1)
    //     .clamp(0, WAYPOINTS.len() - 1);
    //
    // println!("\ntwpi {}, remain {:?}", target_waypoint_idx, remaining_waypoints);

    // Attempt 1
    //     if !counts.contains_key(&current_waypoint)
    //         || !remaining_waypoints.contains(&current_waypoint)
    //     {
    //         target_waypoint_idx = (target_waypoint_idx + 1) % WAYPOINTS.len();
    //         print!("{} ", target_waypoint_idx);
    //         print!("-> ");
    //         continue;
    //     }
    //
    //     if counts[&current_waypoint] > 0 {
    //         let add = if target_waypoint_idx == 0 {
    //             WAYPOINTS.len()
    //         } else {
    //             target_waypoint_idx
    //         };
    //         distance += add;
    //         print!("+{} ", add);
    //
    //         let frequency = counts.entry(current_waypoint).or_insert(0);
    //         *frequency -= 1;
    //     } else {
    //         remaining_waypoints.retain(|w| *w != current_waypoint);
    //
    //         print!("oh-oh ran out, new: {} ", target_waypoint_idx);
    //     }
    //
    //     println!("{:?} {}", remaining_waypoints, current_waypoint);
    //}

    println!("Distance rearranged: {}", distance);
}
