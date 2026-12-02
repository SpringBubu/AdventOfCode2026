pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let input = std::fs::read_to_string("./assets/instructions.txt")?;

    let order = "roygbv";
    let mut distance = 0;

    for instruction in input.chars().enumerate() {
        for waypoint in order.chars() {
            if instruction.1 == waypoint {
                break;
            }
            distance += 1;
        }
    }

    println!("Distance {}", distance);

    Ok(())
}
