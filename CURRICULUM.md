# Learning Rust — Personalized Curriculum

> For an experienced full-stack dev (JS/TS, Ruby, some C/C++)

## How This Works

Each module has a **concepts** section and a **project** to build. Your C/C++ background means you already have intuitions about memory, pointers, and stack vs heap — Rust formalizes these into compile-time guarantees. Your JS/TS and Ruby experience means you'll feel at home with iterators, closures, pattern matching, and expressive type systems.

I'll be here to explain concepts, review your code, and help you debug compiler errors (you'll see a lot of those — it's normal and actually the point).

---

## Module 1: Setup & First Impressions
**Goal:** Get the toolchain running, understand Cargo, and feel the basics.

- **Concepts:** `rustup`, `cargo`, crates, `fn main()`, `let`, `mut`, scalar & compound types, `println!` macro, basic control flow (`if`, `loop`, `while`, `for`)
- **Coming from JS/TS:** Variables are immutable by default (like `const` everywhere). No `undefined`/`null` — Rust uses `Option<T>` instead.
- **Project:** Build a CLI temperature converter (°F ↔ °C). Parse args, handle invalid input with `match`.

## Module 2: Ownership & Borrowing (The Big One)
**Goal:** Understand Rust's killer feature — memory safety without a garbage collector.

- **Concepts:** Ownership rules, move semantics, `Copy` vs `Clone`, references (`&` and `&mut`), borrowing rules, lifetimes (intro), slices (`&str` vs `String`)
- **Coming from C/C++:** Think of this as the compiler enforcing the rules you already follow manually — no dangling pointers, no double frees, no data races. But at compile time.
- **Coming from JS/Ruby:** You've never had to think about this. This module will be the steepest learning curve. Take your time.
- **Project:** Build a simple bank account ledger — create accounts, transfer between them. Experience how the borrow checker prevents you from holding two mutable references.

## Module 3: Structs, Enums & Pattern Matching
**Goal:** Learn Rust's core data modeling tools.

- **Concepts:** Structs (named, tuple, unit), `impl` blocks, methods vs associated functions, enums with data, `match` (exhaustive), `if let`, `Option<T>`, `Result<T, E>`
- **Coming from TS:** Enums with data are like discriminated unions but way more powerful. `Result` replaces try/catch.
- **Project:** Build a task manager (todo list) with status enums (`Todo`, `InProgress`, `Done`), filtering, and file persistence using `Result` for error handling.

## Module 4: Error Handling
**Goal:** Master Rust's explicit, type-driven error handling.

- **Concepts:** `Result<T, E>`, `Option<T>`, the `?` operator, custom error types, `unwrap()` vs proper handling, `anyhow` and `thiserror` crates
- **Coming from JS/Ruby:** No exceptions. No `try/catch`. Errors are values you must handle. It feels verbose at first, then you realize you never get surprised at runtime.
- **Project:** Build a CSV parser that reads a file, validates rows, collects errors, and produces a summary report. Handle malformed input gracefully.

## Module 5: Collections, Iterators & Closures
**Goal:** Write idiomatic, functional-style Rust.

- **Concepts:** `Vec<T>`, `HashMap<K, V>`, `HashSet<T>`, iterator adaptors (`map`, `filter`, `fold`, `collect`), closures, `impl Fn` / `FnMut` / `FnOnce`, method chaining, turbofish `::<>`
- **Coming from JS/Ruby:** You'll feel right at home — this is like `.map().filter().reduce()` but with zero-cost abstractions (compiles to the same code as a hand-written loop).
- **Project:** Build a log analyzer — read a log file, parse entries, compute stats (requests/sec, error rates, top endpoints) using iterator chains.

## Module 6: Traits & Generics
**Goal:** Understand Rust's approach to polymorphism and code reuse.

- **Concepts:** Traits (like interfaces), default implementations, trait bounds, `impl Trait`, generic functions & structs, `where` clauses, common std traits (`Display`, `Debug`, `Clone`, `PartialEq`, `From`/`Into`), derive macros
- **Coming from TS:** Traits ≈ interfaces, but they can also provide default implementations and work with generics in more powerful ways. No inheritance — composition via traits.
- **Project:** Build a plugin-based text transformer — define a `Transform` trait, implement multiple transformers (uppercase, ROT13, reverse, etc.), chain them generically.

## Module 7: Lifetimes (For Real This Time)
**Goal:** Understand lifetime annotations and when/why the compiler needs your help.

- **Concepts:** Lifetime elision rules, explicit lifetime annotations (`'a`), lifetimes in structs, lifetime bounds on traits/generics, `'static`
- **Coming from C/C++:** This is the compiler asking you to prove that references won't dangle — annotations are hints to the borrow checker, not runtime behavior.
- **Project:** Build a text search library that returns references into the original text (like `grep`). The results borrow from the input — lifetimes make this safe.

## Module 8: Smart Pointers & Interior Mutability
**Goal:** Go beyond simple references.

- **Concepts:** `Box<T>`, `Rc<T>`, `Arc<T>`, `RefCell<T>`, `Mutex<T>`, `Deref` / `Drop` traits, when to use each, recursive data structures
- **Coming from C/C++:** `Box` ≈ `unique_ptr`, `Rc` ≈ `shared_ptr`, but Rust's type system prevents misuse at compile time.
- **Project:** Build a simple expression tree evaluator (AST) — parse math expressions into a tree using `Box`, evaluate them, and pretty-print with `Display`.

## Module 9: Concurrency
**Goal:** Fearless concurrency — Rust's compile-time guarantees extend to threads.

- **Concepts:** `std::thread`, `move` closures, `Send` / `Sync` traits, `Arc<Mutex<T>>`, channels (`mpsc`), `rayon` crate for data parallelism, `async`/`await` intro with `tokio`
- **Coming from JS:** You know the event loop and `async/await`. Rust has real threads AND async. The compiler prevents data races at compile time.
- **Project:** Build a concurrent web scraper — fetch multiple URLs in parallel, parse results, aggregate data. First with threads + channels, then refactor to async/tokio.

## Module 10: Modules, Crates & Project Structure
**Goal:** Organize real-world Rust code.

- **Concepts:** `mod`, `pub`, `use`, file/folder module conventions, workspaces, `Cargo.toml` dependencies, features, `lib.rs` vs `main.rs`, documentation (`///`), tests (`#[test]`, `#[cfg(test)]`)
- **Coming from JS/TS:** Think `mod` ≈ ES modules, `pub` ≈ `export`, `Cargo.toml` ≈ `package.json`. But the module system is more explicit.
- **Project:** Refactor one of your earlier projects into a well-structured workspace with a library crate and a binary crate, full tests, and documentation.

## Module 11: Traits Deep Dive — Dynamic Dispatch & Advanced Patterns
**Goal:** Unlock advanced trait usage.

- **Concepts:** Trait objects (`dyn Trait`), static vs dynamic dispatch, object safety, associated types, operator overloading, `From`/`Into`/`TryFrom`, the newtype pattern, orphan rules
- **Project:** Build a shape calculator with a `Shape` trait — use both static and dynamic dispatch, implement operator overloading for combining shapes, and explore the tradeoffs.

## Module 12: Capstone — Build a Real CLI Tool
**Goal:** Bring it all together.

- **Concepts:** `clap` for arg parsing, `serde` + `serde_json` for serialization, file I/O, error handling with `anyhow`, colored terminal output, integration tests
- **Project:** Build a personal **project scaffolder** (like `create-react-app` but for your own templates) — reads template configs from JSON/TOML, prompts for input, generates project directories, handles errors gracefully. Publish it to crates.io if you want!

---

## Bonus Modules (When You're Ready)

- **Unsafe Rust & FFI** — calling C libraries, raw pointers, when `unsafe` is appropriate
- **Macros** — declarative (`macro_rules!`) and procedural macros
- **WebAssembly** — compile Rust to WASM (great for your web background!)
- **Web with Rust** — Axum or Actix-web for backend APIs
- **Embedded / Systems** — no_std, embedded Rust

---

## Resources

- [The Rust Book](https://doc.rust-lang.org/book/) — the official guide, excellent
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/) — learn by code
- [Rustlings](https://github.com/rust-lang/rustlings) — small exercises
- [std library docs](https://doc.rust-lang.org/std/) — you'll live here
- [Compiler errors index](https://doc.rust-lang.org/error_codes/) — when the compiler yells at you

---

## Current Progress

- [x] Module 1: Setup & First Impressions ✅ (2026-04-04)
- [x] Module 2: Ownership & Borrowing ✅ (2026-04-04)
- [ ] Module 3: Structs, Enums & Pattern Matching
- [ ] Module 4: Error Handling
- [ ] Module 5: Collections, Iterators & Closures
- [ ] Module 6: Traits & Generics
- [ ] Module 7: Lifetimes
- [ ] Module 8: Smart Pointers & Interior Mutability
- [ ] Module 9: Concurrency
- [ ] Module 10: Modules, Crates & Project Structure
- [ ] Module 11: Traits Deep Dive
- [ ] Module 12: Capstone Project
