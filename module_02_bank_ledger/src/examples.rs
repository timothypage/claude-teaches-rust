// ============================================
// MODULE 2: Ownership & Borrowing
// ============================================
// Run with: cargo run
// Uncomment one section at a time to explore!

fn main() {
    // ========================================
    // 1. OWNERSHIP BASICS
    // ========================================
    // Rule 1: Each value has exactly ONE owner
    // Rule 2: When the owner goes out of scope, the value is DROPPED (freed)

    {
        let s = String::from("hello"); // s owns this heap-allocated string
        println!("{s}");
    } // s goes out of scope — String is dropped, heap memory is freed
      // This is like RAII in C++ — destructor runs automatically

    // Compare: in JS/Ruby, the GC would clean this up eventually.
    // In C, you'd call free(). In Rust, it's automatic AND deterministic.

    // ========================================
    // 2. MOVE SEMANTICS — The Big Surprise
    // ========================================
    // For heap-allocated types (String, Vec, etc.), assignment MOVES the value.

    let s1 = String::from("hello");
    let s2 = s1; // s1 is MOVED into s2. s1 is now INVALID.

    // println!("{s1}"); // ❌ COMPILE ERROR: "value used after move"
    println!("{s2}"); // ✅ s2 is the owner now

    // WHY? Think about it from a C perspective:
    // String is basically { ptr, len, capacity } on the stack, pointing to heap data.
    // If both s1 and s2 were valid, they'd both point to the same heap memory.
    // When both go out of scope → double free! 💥
    // Rust prevents this by invalidating s1 after the move.

    // This is like std::move in C++ — but it's the DEFAULT in Rust.

    // ========================================
    // 3. COPY vs CLONE
    // ========================================

    // Simple stack types implement the Copy trait — they're cheap to duplicate
    let x = 42;
    let y = x; // x is COPIED, not moved (it's just an i32 on the stack)
    println!("x={x}, y={y}"); // ✅ Both valid!

    // Copy types: integers, floats, bools, chars, tuples of Copy types
    // NOT Copy: String, Vec, anything that owns heap data

    // If you WANT a deep copy of a heap type, use .clone()
    let s1 = String::from("hello");
    let s2 = s1.clone(); // Explicitly copies the heap data
    println!("s1={s1}, s2={s2}"); // ✅ Both valid — independent copies

    // .clone() is like strdup() in C, or structuredClone() in JS.
    // It's explicit because it's expensive — Rust doesn't hide costs.

    // ========================================
    // 4. OWNERSHIP AND FUNCTIONS
    // ========================================
    // Passing a value to a function MOVES it (for non-Copy types)

    fn takes_ownership(s: String) {
        println!("I own it now: {s}");
    } // s is dropped here

    fn makes_copy(n: i32) {
        println!("I got a copy: {n}");
    }

    let my_string = String::from("hello");
    takes_ownership(my_string);
    // println!("{my_string}"); // ❌ COMPILE ERROR: my_string was moved!

    let my_number = 42;
    makes_copy(my_number);
    println!("{my_number}"); // ✅ Fine — i32 is Copy

    // This is where JS/Ruby devs go "wait WHAT?"
    // You're used to passing objects by reference implicitly.
    // Rust passes by VALUE (moving or copying), and it's explicit.

    // ========================================
    // 5. REFERENCES & BORROWING — The Solution
    // ========================================
    // Instead of transferring ownership, you can BORROW with &

    fn calculate_length(s: &String) -> usize {
        // s is a reference — it borrows, doesn't own
        s.len()
    } // s goes out of scope, but since it doesn't own the String, nothing is dropped

    let s1 = String::from("hello");
    let len = calculate_length(&s1); // &s1 creates a reference — borrowing
    println!("'{s1}' is {len} chars"); // ✅ s1 is still valid!

    // Think of & as: "I'm lending you this, I want it back"
    // In C terms: it's a pointer, but the compiler guarantees it's always valid.

    // ========================================
    // 6. MUTABLE REFERENCES — &mut
    // ========================================
    // Shared references (&T) are read-only. To modify, you need &mut T.

    fn add_world(s: &mut String) {
        s.push_str(", world!");
    }

    let mut s = String::from("hello"); // Must be `mut` to allow mutable borrows
    add_world(&mut s);
    println!("{s}"); // "hello, world!"

    // THE BIG RULE:
    // You can have EITHER:
    //   - Any number of shared references (&T)    — multiple readers OK
    //   - Exactly ONE mutable reference (&mut T)   — one writer, no readers
    //
    // NEVER both at the same time.

    // This is like a read-write lock, but enforced at COMPILE TIME.
    // It's how Rust prevents data races without a runtime cost.

    // ========================================
    // 7. THE BORROW CHECKER IN ACTION
    // ========================================

    let mut s = String::from("hello");

    let r1 = &s;     // ✅ shared borrow
    let r2 = &s;     // ✅ another shared borrow — fine!
    println!("{r1}, {r2}");
    // r1 and r2 are no longer used after this point, so their borrows end

    let r3 = &mut s;  // ✅ mutable borrow — OK because r1, r2 are done
    r3.push_str("!");
    println!("{r3}");

    // But this would FAIL:
    // let r1 = &s;
    // let r3 = &mut s;     // ❌ can't borrow as mutable while also borrowed as immutable
    // println!("{r1}, {r3}");

    // ========================================
    // 8. STRING SLICES — &str vs String
    // ========================================
    // Now this will click!

    // String = owned, heap-allocated, growable (like std::string in C++)
    // &str   = a reference to a string slice (a view into string data)

    let s = String::from("hello world");

    let hello: &str = &s[0..5];   // slice: pointer + length, borrows from s
    let world: &str = &s[6..11];

    println!("{hello} {world}");

    // String literals are &str — they're baked into the binary
    let literal: &str = "I live in the binary";
    println!("{literal}");

    // Prefer &str in function parameters — it accepts both String and &str:
    fn greet(name: &str) {
        println!("Hello, {name}!");
    }

    greet("world");                     // &str ✅
    greet(&s);                          // &String auto-coerces to &str ✅
    greet(&String::from("Rust"));       // also fine ✅

    // ========================================
    // 9. DANGLING REFERENCES — The Compiler Saves You
    // ========================================
    // In C, you can return a pointer to a local variable → dangling pointer → UB
    // Rust won't let you:

    // fn dangle() -> &String {       // ❌ WON'T COMPILE
    //     let s = String::from("hello");
    //     &s  // s is dropped at end of fn — reference would dangle!
    // }

    // Instead, return the owned value:
    fn no_dangle() -> String {
        let s = String::from("hello");
        s // ownership is moved OUT to the caller — no dangling!
    }

    let s = no_dangle();
    println!("{s}");

    println!("\n✅ All examples passed!");
}
