# Guessing Game

A command-line number guessing game written while learning Rust. The crate holds two versions of the same game so the progression is visible:

| Binary | What it is | Chapters |
| --- | --- | --- |
| `original` | The guessing game from the Rust Book, built with `rand` and `std::io` | 2 |
| `refactored` | The same game with selectable difficulty levels, restructured with traits and methods | 10 |

## Run it

From the workspace root:

```bash
cargo run -p guessing-game --bin original
cargo run -p guessing-game --bin refactored
```

## How the game works

The program picks a secret number, and you guess until you get it right. After each guess it tells you whether you were too high, too low, or correct. Invalid input is rejected without ending the game.

## The refactor

The refactored version adds difficulty levels:

- **[Level 1 name]:** [range of the secret number, number of allowed guesses, or whatever applies]
- **[Level 2 name]:** [...]
- **[Level 3 name]:** [...]

### What changed from the original

- [e.g. The settings for each level now live in one place instead of being scattered through `main`]
- [e.g. The comparison of a guess against the secret number is its own function or method]
- [e.g. Describe the one structural change you're proudest of, and why]

### Chapter 10 concepts used

- **Traits:** [name the trait you defined, what it requires, and why a trait fits this problem]
- **Methods:** [which types got methods, and what they do]
- [Any generics or lifetimes you used, or delete this line if you didn't use any]

## Example session

```text
[Paste a short real session from the refactored version here]
```

## Tests

None yet. I wrote these before covering testing in the Book. After Chapter 11 I plan to move the comparison logic into a testable function and add unit tests.

## What I learned

[Two or three sentences. What was awkward in the first version, and what did the traits and methods make easier? Mention one thing that confused you and how you resolved it.]
