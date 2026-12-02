# Guessing Game

A command-line number guessing game written while learning Rust. The crate holds two versions of the same game so the progression is visible:

| Binary | What it is | Chapters |
| --- | --- | --- |
| `guessing_game` | The guessing game from the Rust Book, built with `rand` and `std::io` | 2 |
| `guessing_game_diff` | The same game with selectable difficulty levels, restructured with traits and methods | 10 |

## Run it

From the workspace root:

```bash
cargo run -p ch02_guessing_game --bin guessing_game
cargo run -p ch02_guessing_game --bin guessing_game_diff
```

## How the game works - guessing_game

The program picks a secret number, and you guess until you get it right. After each guess it tells you whether you were too high, too low, or correct. Invalid input is rejected without ending the game.

## The guessing_game_diff

In this version I added difficulty levels using traits and methods: the range of the secret number remains thesame for each difficulty, but the number of the allowed guesses are differencr

- **[Easy]:** [number of allowed guesses = 10]
- **[Medium]:** [number of allowed guesses = 5]
- **[Hrd]:** [number of allowed guesses = 3]



### Why the  guessing_game_diff

I am currently in Chapter 10 of the Rust Book, the Browns Unversity version, I want to apply my knowledge of Traits and also structs and Method from chapter 5 and see how i can use them to improve the guessing game.

## Example session

```text
[Paste a short real session from the refactored version here]
```

## Tests

None yet. I wrote these before covering testing in the Book, which is the next chapter that i am moving to {Chapter 11}. I will come back to write the test for these codes both of them after chapter 11

## What I learned

I am currently in chapter 10 and i am trying to fully understand how lifetimes works, which means I still have couple of Youtube videos to watch 


