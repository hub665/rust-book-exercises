// "io": input/output library which comes from the standard library called "std"

use std::cmp::Ordering;
use std::io;

trait Difficulty {
    fn get_range(&self) -> std::ops::RangeInclusive<u32>;
    fn max_attempts(&self) -> Option<u32>;
}

struct Easy;
struct Medium;
struct Hard;

impl Difficulty for Easy {
    fn get_range(&self) -> std::ops::RangeInclusive<u32> {
        1..=100
    }

    fn max_attempts(&self) -> Option<u32> {
        Some(10)
    }
}

impl Difficulty for Medium {
    fn get_range(&self) -> std::ops::RangeInclusive<u32> {
        1..=100
    }

    fn max_attempts(&self) -> Option<u32> {
        Some(5)
    }
}

impl Difficulty for Hard {
    fn get_range(&self) -> std::ops::RangeInclusive<u32> {
        1..=100
    }

    fn max_attempts(&self) -> Option<u32> {
        Some(3)
    }
}

fn play_game(difficulty: &dyn Difficulty) {
    let secret_number = rand::random_range(difficulty.get_range());

    let max_attempts = difficulty.max_attempts().unwrap_or(u32::MAX);

    for attempt in 1..=max_attempts {
        println!("Attempt {}/{}", attempt, max_attempts);
        println!("Please input your guess");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid number.");
                continue;
            }
        };

        println!("You guessed: {}", guess);

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                return;
            }
        }
    }

    println!(
        "You've used all your attempts. The secret number was {}.",
        secret_number
    );
}

fn main() {
    println!("Choose a difficulty level: easy, medium, hard");

    let mut choice = String::new();
    io::stdin()
        .read_line(&mut choice)
        .expect("Failed to read line");

    let d: Box<dyn Difficulty> = match choice.trim().to_lowercase().as_str() {
        "easy" => Box::new(Easy),
        "medium" => Box::new(Medium),
        "hard" => Box::new(Hard),
        _ => panic!("Invalid difficulty level"),
    };

    play_game(&*d);
}
