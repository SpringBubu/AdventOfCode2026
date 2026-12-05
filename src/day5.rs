use std::collections::HashSet;

pub fn run() {
    let input = std::fs::read_to_string("./assets/button_presses.txt").unwrap();

    let button_presses: Vec<&str> = input.strip_suffix("\n").unwrap().split(" ").collect();

    println!("{:?}", button_presses);

    let mut combinations: Vec<(&str, &str, &str)> = Vec::new();

    for &first in button_presses.iter() {
        for &second in button_presses.iter() {
            for &third in button_presses.iter() {
                combinations.push((first, second, third));
            }
        }
    }

    let mut numbers: HashSet<u32> = HashSet::new();

    for &(first, second, third) in combinations.iter() {
        let res1 = match_button_press(first, 0);
        let res2 = match_button_press(second, res1);
        let result = match_button_press(third, res2);

        println!("{}: {}", res1, first);
        println!("{}: {}{}", res2, first, second);
        println!("{}: {}{}{}", result, first, second, third);

        numbers.insert(result);
    }

    let mut sum = 0;
    numbers.iter().for_each(|n| sum += n);

    dbg!(sum);
}

fn get_digit(str: &str, index: usize) -> u32 {
    str.chars().nth(index).unwrap().to_digit(10).unwrap()
}

fn match_button_press(button_press: &str, mut number: u32) -> u32 {
    let base: u32 = 10;

    match button_press {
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

                    if number == 0 {
                        number = if from == 0 { to } else { 0 };
                        return number;
                    }

                    while num > 0 {
                        let digit = num % 10;

                        let new_digit = if digit == from { to } else { digit };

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

    number
}
