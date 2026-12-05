pub fn run() {
    let input = std::fs::read_to_string("./assets/button_presses.txt").unwrap();

    let button_presses: Vec<&str> = input.strip_suffix("\n").unwrap().split(" ").collect();

    println!("{:?}", button_presses);

    let mut number: u32 = 0;

    let base: u32 = 10;

    for button_press in button_presses.iter() {
        match *button_press {
            "[oct]" => {
                let mut num = number;
                let mut octal = 0;

                let mut position = 0;

                while num > 0 {
                    let remainder = num % 8;

                    octal += remainder * base.pow(position);

                    num /= 8;
                    position += 1;
                }

                number = octal;
            }
            "[bksp]" => {
                number /= 10;
            }
            s => match s.chars().nth(1).unwrap() {
                '*' => {
                    let multiplicant = get_digit(s, 2);
                    number *= multiplicant;
                }
                '/' => {
                    let dividend = get_digit(s, 2);
                    number /= dividend;
                }
                _ => match s.chars().nth(3).unwrap_or(' ') {
                    '>' => {
                        let from = get_digit(s, 1);
                        let to = get_digit(s, 4);

                        let mut num = number;
                        let mut replaced = 0;

                        let mut position = 0;

                        while num > 0 {
                            let digit = num % 10;

                            let new_digit = if digit == from {
                                to
                            } else {
                                digit
                            };

                            replaced += new_digit * base.pow(position);

                            num /= 10;
                            position += 1;
                        }

                        number = replaced;
                    }
                    ' ' => {
                        let addend = get_digit(s, 1);
                        number *= 10;
                        number += addend;
                    }
                    _ => panic!("Invalid Input"),
                },
            },
        };

        dbg!(number);
    }
}

fn get_digit(str: &str, index: usize) -> u32 {
    str.chars().nth(index).unwrap().to_digit(10).unwrap()
}
