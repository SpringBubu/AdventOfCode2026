mod day1;

fn main() {
    print_seperator(" Day 1: ");
    day1::run();
}

fn print_seperator(txt: &'static str) {
    println!("---{}--------------------------------------------------------------------------------", txt);
}
