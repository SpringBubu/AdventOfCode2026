use std::collections::HashSet;

pub fn run() {
    let input = std::fs::read_to_string("./assets/map.txt").unwrap();

    part1(&input);
    part2(&input);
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
                trees.insert((i, j));
            }
        }
    }

    for &(x_0, y_0) in trees.iter() {
        let mut x_1 = x_0;
        let mut y_1 = y_0;

        while x_1 < width && y_1 < height {
            x_1 += 1;
            y_1 += 1;

            if !trees.contains(&(x_1, y_1))
                || !trees.contains(&(x_0, y_1))
                || !trees.contains(&(x_1, y_0))
            {
                continue;
            }

            square_count += 1;
        }
    }

    println!("There are {} squares on the map.", square_count);
}

fn part2(input: &str) {
    let mut square_count = 0;

    let mut trees: HashSet<(usize, usize)> = HashSet::new();
    let mut trees_double: HashSet<(i32, i32)> = HashSet::new();
    let rows: Vec<&str> = input.split('\n').collect();

    for (i, row) in rows.iter().enumerate() {
        for (j, column) in row.chars().enumerate() {
            if column == '#' {
                trees.insert((i, j));
                trees_double.insert((i as i32 * 2, j as i32 * 2)); // double to avoid divisions and floats
            }
        }
    }

    for &(x_0, y_0) in trees.iter() {
        for &(x_1, y_1) in trees.iter() {
            if x_0 >= x_1 && y_0 >= y_1 {
                continue;
            }

            let half_diagonal_vec_x = (x_1 as f64 - x_0 as f64) / 2.0;
            let half_diagonal_vec_y = (y_1 as f64 - y_0 as f64) / 2.0;

            let middle_x = x_0 as f64 + half_diagonal_vec_x;
            let middle_y = y_0 as f64 + half_diagonal_vec_y;

            let x_2 = middle_x + half_diagonal_vec_y;
            let y_2 = middle_y - half_diagonal_vec_x;

            if (x_2 - 0.5) == x_2.floor() || (y_2 - 0.5) == y_2.floor() {
                continue;
            }

            if !trees.contains(&(x_2 as usize, y_2 as usize)) {
                continue;
            }

            let x_3 = middle_x - half_diagonal_vec_y;
            let y_3 = middle_y + half_diagonal_vec_x;

            if (x_3 - 0.5) == x_3.floor() || (y_3 - 0.5) == y_3.floor() {
                continue;
            }

            if !trees.contains(&(x_3 as usize, y_3 as usize)) {
                continue;
            }

            square_count += 1;
        }
    }

    println!(
        "There are {} squares on the map, considering rotation",
        square_count
    );
}
