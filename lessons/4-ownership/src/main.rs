fn main() {
    scope_and_ownership();
    copy_and_move();
    return_ownership();
    references_and_borrowing();
    mutable_references();
    dangling_references();
    test_slice();
    string_slice();
}

// === 1. Scope and ownership ===
// A value is dropped when its owner goes out of scope.
// Passing a `String` into a function moves ownership into it.
fn scope_and_ownership() {
    let text = String::from("hello");
    takes_ownership(text); // `text` is no longer usable here

    let mut text = String::from("hello");
    text.push_str(", world!");
    println!("{text}");
}

fn takes_ownership(some_string: String) {
    println!("{some_string}");
}

// === 2. Copy vs. move ===
// Stack values (like `i32`) are copied; heap values (like `String`) are moved.
fn copy_and_move() {
    let x = 5;
    let y = x;
    println!("x = {x}, y = {y}");

    let original = String::from("hello");
    let moved = original; // `original` is invalid from here on
    println!("moved = {moved}");
}

// === 3. Returning ownership ===
// A function can hand ownership back by returning the value.
fn return_ownership() {
    let text = String::from("hello");
    let (text, len) = calculate_length(text);
    println!("The length of '{text}' is {len}");
}

fn calculate_length(text: String) -> (String, usize) {
    let length = text.len();
    (text, length)
}

// === 4. References and borrowing ===
// `&` borrows a value without taking ownership.
fn references_and_borrowing() {
    let text = String::from("hello");
    let len = calculate_length_ref(&text);
    println!("The length of '{text}' is {len}");
}

fn calculate_length_ref(text: &String) -> usize {
    text.len()
}

// === 5. Mutable references ===
// `&mut` lets a function modify a borrowed value (one at a time).
fn mutable_references() {
    let mut text = String::from("hello");
    change(&mut text);
    println!("{text}");
}

fn change(text: &mut String) {
    text.push_str(", world");
}

// === 6. Dangling references ===
// Returning `&s` would point to freed memory (a compile error), so return `s`.
fn dangling_references() {
    let reference_to_nothing = dangle();
    println!("{reference_to_nothing}");
}

fn dangle() -> String {
    let s = String::from("hello");
    s
}

// === 7. Slices ===
// A slice borrows part of a collection without copying it.
fn first_word(s: &String) -> usize {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return i;
        }
    }

    s.len()
}

fn test_slice() {
    let s = String::from("hello world");
    let word = first_word(&s);
    println!("The first word is: {}", &s[0..word]);

    let a = [1, 2, 3, 4, 5];
    let slice = &a[0..2];
    println!("slice: {:?}", slice);
}

fn string_slice() {
    let s = String::from("hello world");
    let hello = &s[0..5];
    let world = &s[6..11];
    println!("hello: {hello}, world: {world}");
}
