use rand::prelude::*;
use std::cmp::Ordering;
use std::io;

fn main() {
    // === 1. Setup ===
    // `rand` is an external crate declared in Cargo.toml.
    println!("Guess the number!");
    let secret_number = rand::rng().random_range(1..=100);
    println!("The secret number is: {secret_number}"); // debug aid

    // === 2. Game loop ===
    // `loop` repeats until `break`.
    loop {
        println!("Please input your guess.");

        // === 3. Read input ===
        // `mut` because `read_line` appends into the string.
        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        // === 4. Parse input ===
        // Shadowing reuses the name `guess` with a new type (u32).
        // `match` on the `Result`: keep the number, or retry on bad input.
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        println!("You guessed: {guess}");

        // === 5. Compare ===
        // `cmp` returns an `Ordering`, which `match` handles exhaustively.
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
