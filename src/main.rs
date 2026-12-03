mod day1;
mod day2;
mod day3;

fn main() {
    print_seperator(" Day 1: ");
    day1::run();
    print_seperator(" Day 2: ");
    day2::run();
    print_seperator(" Day 3: ");
    day3::run();
}

fn print_seperator(txt: &'static str) {
    println!("---{}--------------------------------------------------------------------------------", txt);
}
