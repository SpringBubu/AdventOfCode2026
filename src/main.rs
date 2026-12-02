mod day1;
mod day2;

fn main() {
    print_seperator(" Day 1: ");
    day1::run();
    print_seperator(" Day 2: ");
    let _ = day2::run();
}

fn print_seperator(txt: &'static str) {
    println!("---{}--------------------------------------------------------------------------------", txt);
}
