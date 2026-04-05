# Learning Rust — Session Notes

## Session 1 (2026-04-04): Module 1 — Setup & First Impressions

### What we covered
- Installed/updated Rust to 1.94.1
- Created first Cargo project (`module_01_temp_converter`)
- Walked through a concepts tour: variables, mutability, types, strings, printing, control flow, loops, functions, match
- Built a CLI temperature converter (°F ↔ °C) that parses command-line args

### Key concepts Tim picked up
- **`let` is immutable by default**, `let mut` to opt in
- **`match`** for exhaustive pattern matching on `Option<T>` and `Result<T, E>`
- **`Option<T>`** = `Some(val)` | `None` — Rust's replacement for null
- **`Result<T, E>`** = `Ok(val)` | `Err(e)` — Rust's replacement for exceptions
- **`if/else` is an expression** — use it where you'd use a ternary in JS
- **Ranges are real values** (`1..5`, `1..=5`) with methods like `.contains()`
- **`String` vs `&str`** — owned vs borrowed string (to be explored more in Module 2)
- **`.as_str()`** to match a `String` against string literals
- **`cargo fmt`** for auto-formatting (4-space indent, trailing commas)
- **`cargo run -- args`** to pass CLI arguments

### Things to clean up (optional)
- Replace `panic!()` calls with graceful `println!` + `return` for missing args
- Fix typo: `celcius_to_farenheit` → `celsius_to_fahrenheit`

### Next up: Module 2 — Ownership & Borrowing
This is the big one. Core concepts:
- Ownership rules (each value has one owner, dropped when owner goes out of scope)
- Move semantics (assigning a `String` moves it, unlike JS where everything is a reference)
- Borrowing (`&` and `&mut`) — how to use values without taking ownership
- The borrow checker — Rust's compile-time guarantee against dangling refs and data races
- `String` vs `&str` will finally make full sense

Project: Bank account ledger — will make ownership tangible through transfers and shared access.
