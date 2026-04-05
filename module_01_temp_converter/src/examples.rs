fn main() {
    // === VARIABLES ===
    // Immutable by default (like `const` in JS, but for everything)
    let x = 5;
    // x = 6;  // ❌ Won't compile! Immutable.

    // Opt into mutability explicitly
    let mut y = 5;
    y = 6; // ✅ Fine

    // Type annotations (usually inferred, like TypeScript's inference)
    let age: u32 = 30; // unsigned 32-bit integer
    let pi: f64 = 3.14; // 64-bit float
    let active: bool = true;
    let letter: char = 'A'; // single Unicode character (4 bytes!)

    // === STRINGS ===
    // Two main string types:
    let greeting: &str = "hello"; // string slice — borrowed, immutable, like a view
    let name: String = String::from("Tim"); // owned, heap-allocated, growable (like JS string)
    // We'll dig into this distinction in Module 2 (ownership)

    // === PRINTING ===
    // println! is a macro (note the !), not a function
    // {} is a placeholder, like template literals in JS
    println!("x = {}, y = {}", x, y);
    println!("Hello, {}! Age: {}, Pi: {}", name, age, pi);
    println!("Active: {}, Letter: {}", active, letter);

    // Debug printing with {:?} — like console.log for complex types
    println!("greeting = {:?}", greeting);

    // === CONTROL FLOW ===
    // No parentheses needed around conditions (unlike JS/C)
    if age > 18 {
        println!("Adult");
    } else {
        println!("Minor");
    }

    // if is an EXPRESSION (returns a value!) — like ternary but better
    let status = if active { "online" } else { "offline" };
    println!("Status: {}", status);

    // === LOOPS ===
    // Rust has 3 kinds of loops:

    // 1. loop — infinite, break to exit (can return a value!)
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 5 {
            break counter * 2; // break WITH a value — very Rust
        }
    };
    println!("Loop result: {}", result); // 10

    // 2. while
    let mut n = 3;
    while n > 0 {
        println!("{}!", n);
        n -= 1;
    }

    // 3. for — the one you'll use most (like for...of in JS)
    for i in 1..=5 {
        // 1..=5 is an inclusive range [1,2,3,4,5]
        // 1..5  would be exclusive  [1,2,3,4]
        print!("{} ", i);
    }
    println!(); // newline

    // Iterating a collection
    let colors = ["red", "green", "blue"]; // array (fixed size, stack allocated)
    for color in colors {
        println!("Color: {}", color);
    }

    // === FUNCTIONS ===
    let temp_f = 72.0;
    let temp_c = fahrenheit_to_celsius(temp_f);
    println!("{:.1}°F = {:.1}°C", temp_f, temp_c); // {:.1} = 1 decimal place

    // === MATCH ===
    // Like switch but exhaustive — you MUST handle all cases
    let grade = 85;
    let letter_grade = match grade {
        90..=100 => "A",
        80..=89 => "B",
        70..=79 => "C",
        60..=69 => "D",
        _ => "F", // _ is the catch-all (like default:)
    };
    println!("Grade {}: {}", grade, letter_grade);
}

// Functions: parameters need type annotations, return type after ->
fn fahrenheit_to_celsius(f: f64) -> f64 {
    // No semicolon on last line = implicit return (like Ruby!)
    // You can also write: return (f - 32.0) * 5.0 / 9.0;
    (f - 32.0) * 5.0 / 9.0
}
