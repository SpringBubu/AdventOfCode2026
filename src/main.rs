mod day1;
mod day2;
mod day3;

mod day5;

fn main() {
    // print_seperator(" Day 1: ");
    // day1::run();
    // print_seperator(" Day 2: ");
    // day2::run();
    // print_seperator(" Day 3: ");
    // day3::run();
    print_seperator(" Day 5: ");
    day5::run();
}

fn print_seperator(txt: &'static str) {
    println!("---{}--------------------------------------------------------------------------------", txt);
}
