fn main() {
    mutability();
    shadowing();
    numeric_operations();
    other_data_types();
    functions();
    if_expressions();
    loops();
}

// === 1. Mutability ===
// Variables are immutable by default; `mut` allows reassignment.
fn mutability() {
    let mut x = 5;
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");
}

// === 2. Shadowing ===
// Re-declaring with `let` creates a new binding; inner scopes shadow independently.
fn shadowing() {
    let x = 5;
    let x = x + 1;

    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}");
    }

    println!("The value of x is: {x}");
}

// === 3. Numeric types and operations ===
// Integers: i8..i128, isize (and unsigned u*). Floats: f32, f64.
// Literals: 98_222, 0xff, 0o77, 0b1111_0000, b'A'.
fn numeric_operations() {
    let sum = 5 + 10;
    let difference = 95.5 - 4.3;
    let product = 4 * 30;
    let quotient = 56.7 / 32.2;
    let truncated = -5 / 3; // integer division truncates toward zero
    let remainder = 43 % 5;

    println!(
        "Sum: {sum}, Difference: {difference}, Product: {product}, Quotient: {quotient}, Truncated: {truncated}, Remainder: {remainder}"
    );
}

// === 4. Other data types ===
// Scalars: bool, char. Compounds: tuple (mixed types), array (one type, fixed size).
fn other_data_types() {
    let t = true;
    let f: bool = false; // explicit type annotation
    let c = 'z';
    let z: char = 'ℤ';
    println!("t: {t}, f: {f}, c: {c}, z: {z}");

    let x: (i32, f64, u8) = (500, 6.4, 1);
    println!("tuple: {}, {}, {}", x.0, x.1, x.2);

    let a: [i32; 5] = [1, 2, 3, 4, 5];
    println!("array: first {}, second {}", a[0], a[1]);
}

// === 5. Functions ===
// Typed parameters; `->` declares the return type; the last expression
// (no semicolon) is the return value.
fn functions() {
    another_function(5, 6);
    let z = plus_one(5);
    println!("The value of z is: {z}");
}

fn another_function(x: i32, y: i32) {
    println!("The value of x is: {x}");
    println!("The value of y is: {y}");
}

fn plus_one(x: i32) -> i32 {
    x + 1
}

// === 6. if expressions ===
// The first branch whose condition is true runs.
fn if_expressions() {
    let number = 6;

    if number % 4 == 0 {
        println!("number is divisible by 4");
    } else if number % 3 == 0 {
        println!("number is divisible by 3");
    } else if number % 2 == 0 {
        println!("number is divisible by 2");
    } else {
        println!("number is not divisible by 4, 3, or 2");
    }
}

// === 7. Loops ===
// `loop` runs until `break` (which can return a value); `for` iterates a
// collection; `while` runs while a condition holds.
fn loops() {
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 10 {
            break counter * 2;
        }
    };
    println!("The result is: {result}");

    for element in [10, 20, 30, 40, 50] {
        println!("the value is: {element}");
    }

    let mut number = 3;
    while number != 0 {
        println!("{number}!");
        number -= 1;
    }
    println!("LIFTOFF!!!");
}
