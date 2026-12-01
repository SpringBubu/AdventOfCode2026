use std::{collections::HashMap, io::BufRead};

pub fn run() {
    let file = std::fs::File::open("./assets/IDs.txt").expect("No such file");
    let reader = std::io::BufReader::new(file);
    let ids: Vec<u32> = reader
        .lines()
        .map(|line| line.unwrap().parse().unwrap())
        .collect();

    let mut counts: HashMap<u32, u32> = HashMap::new();

    ids.iter().for_each(|id| {
        let frequency = counts.entry(*id).or_insert(0);
        *frequency += 1;
    });

    let mut counts_vec: Vec<(&u32, &u32)> = counts.iter().collect();
    counts_vec.sort_by(|a, b| a.1.cmp(b.1).reverse());

    println!("Most common IDs are:\n#   ID   Count\n1. {:?}\n2. {:?}\n3. {:?}\n", counts_vec[0], counts_vec[1], counts_vec[2]);
    println!("Product of three most frequent ids:\n{}\n", counts_vec[0].0 * counts_vec[1].0 * counts_vec[2].0);

    counts_vec.reverse();

    println!("Least common IDs are:\n#   ID   Count\n1. {:?}\n2. {:?}\n3. {:?}\n", counts_vec[0], counts_vec[1], counts_vec[2]);
    println!("Product of three least frequent ids:\n{}\n", counts_vec[0].0 * counts_vec[1].0 * counts_vec[2].0);
}
