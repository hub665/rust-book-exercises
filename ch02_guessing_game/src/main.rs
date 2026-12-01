// "io": input/output library which comes from the standard library called "std"

use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Guess the number!");

    let secret_number = rand::random_range(1..=100);

    loop {
        println!("Please input your guess");

        let mut guess = String::new();
        // :: indicates an associated function which is a function that is implemented on a type in this case "new is the associated function which is implemented on the type String"

        io::stdin()
            .read_line(&mut guess)
            .expect("Failled to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("you guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small"),
            Ordering::Greater => println!("Too big"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
