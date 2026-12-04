use std::collections::HashSet;

pub fn run() {
    let input = std::fs::read_to_string("./assets/map.txt").unwrap();

    part1(&input);
    part2(&input);

    println!();
}

fn part1(input: &str) {
    let mut square_count = 0;

    let mut trees: HashSet<(usize, usize)> = HashSet::new();
    let rows: Vec<&str> = input.split('\n').collect();
    let width = rows[0].len();
    let height = rows.len();

    for (i, row) in rows.iter().enumerate() {
        for (j, column) in row.chars().enumerate() {
            if column == '#' {
                trees.insert((j, i));
            }
        }
    }

    for &(x_0, y_0) in trees.iter() {
        let mut x_1 = x_0;
        let mut y_1 = y_0;

        while x_1 < width && y_1 < height {
            x_1 += 1;
            y_1 += 1;

            if trees.contains(&(x_1, y_1))
                && trees.contains(&(x_0, y_1))
                && trees.contains(&(x_1, y_0))
            {
                square_count += 1;
            }
        }
    }

    println!("There are {} squares on the map.", square_count);
}

fn part2(input: &str) {
    let mut square_count = 0;

    let mut trees: HashSet<(i32, i32)> = HashSet::new();
    let rows: Vec<&str> = input.split('\n').collect();

    for (i, row) in rows.iter().enumerate() {
        for (j, column) in row.chars().enumerate() {
            if column == '#' {
                trees.insert((j as i32, i as i32));
            }
        }
    }

    for &p_0 in trees.iter() {
        for &p_1 in trees.iter() {
            if p_0 == p_1 {
                continue;
            }

            let (x_0, y_0) = p_0;
            let (x_1, y_1) = p_1;

            let dx = x_1 - x_0;
            let dy = y_1 - y_0;

            let p_2 = (x_1 - dy, y_1 + dx);
            let p_3 = (x_0 - dy, y_0 + dx);

            if (trees.contains(&p_2) && trees.contains(&p_3))
                && (p_0 <= p_1 && p_0 <= p_2 && p_0 <= p_3)
            {
                square_count += 1;
            }
        }
    }

    println!(
        "There are {} squares on the map, considering rotation.",
        square_count
    );
}
