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

// Ownership moves a String into a function.
fn scope_and_ownership() {
    let text = String::from("hello");
    takes_ownership(text);

    let mut text = String::from("hello");
    text.push_str(", world!");
    println!("{text}");
}

fn takes_ownership(some_string: String) {
    println!("{some_string}");
}

// Simple values are copied. Strings are moved.
fn copy_and_move() {
    let x = 5;
    let y = x;
    println!("x = {x}, y = {y}");

    let original = String::from("hello");
    let moved = original;
    println!("moved = {moved}");
}

// A function can return ownership of a String.
fn return_ownership() {
    let text = String::from("hello");
    let (text, len) = calculate_length(text);
    println!("The length of '{text}' is {len}");
}

fn calculate_length(text: String) -> (String, usize) {
    let length = text.len();
    (text, length)
}

// Borrowing lets a function use a String without taking ownership. (a pointer)
fn references_and_borrowing() {
    let text = String::from("hello");
    let len = calculate_length_ref(&text);
    println!("The length of '{text}' is {len}");
}

fn calculate_length_ref(text: &String) -> usize {
    text.len()
}

// A mutable reference lets a function change a String.
fn mutable_references() {
    let mut text = String::from("hello");
    change(&mut text);
    println!("{text}");
}

fn change(text: &mut String) {
    text.push_str(", world");
}

// Dangling references
fn dangling_references() {
    let reference_to_nothing = dangle();
    println!("{reference_to_nothing}");
}

fn dangle() -> String {
    let s = String::from("hello");
    // Returning `&s` here would dangle: `s` drops when the function ends.
    // Returning `s` instead moves ownership out, so nothing is dangling.
    s
}

// The Slice Type

fn first_word(s: &String) -> usize {
    let bytes = s.as_bytes(); // Convert the string to an array of bytes.

    for (i, &item) in bytes.iter().enumerate() {
        // Iterate over the array of bytes with index and value.
        if item == b' ' {
            // Check if the byte is a space.
            return i;
        }
    }

    s.len()
}

fn test_slice() {
    let s = String::from("hello world");
    let word = first_word(&s);
    println!("The first word is: {}", &s[0..word]);

    // Slices work on any sequence, not just strings.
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
