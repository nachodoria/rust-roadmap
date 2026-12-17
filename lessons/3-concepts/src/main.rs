// Variables and Mutability

fn main() {
    mutability();
    shadowing();
    numeric_operations();
    other_data_types();
    functions();
    if_expressions();
    loops();
}

fn mutability() {
    let mut x = 5; // `mut` is required to allow reassigning x below.
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");
}

// Shadowing: re-declaring `x` with `let` creates a new binding instead of
// mutating the old one, and each inner scope can shadow it independently.
fn shadowing() {
    let x = 5;

    let x = x + 1;

    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}");
    }

    println!("The value of x is: {x}");
}

// Data Types
//
// Integer types: i8, i16, i32, i64, i128, isize (and the unsigned u* variants).
// Integer literals: decimal 98_222, hex 0xff, octal 0o77, binary 0b1111_0000,
// byte (u8 only) b'A'.

fn numeric_operations() {
    let sum = 5 + 10;
    let difference = 95.5 - 4.3;
    let product = 4 * 30;
    let quotient = 56.7 / 32.2;
    let truncated = -5 / 3;
    let remainder = 43 % 5;

    println!(
        "Sum: {sum}, Difference: {difference}, Product: {product}, Quotient: {quotient}, Truncated: {truncated}, Remainder: {remainder}"
    );
}

fn other_data_types() {
    // Boolean type
    let t = true;
    let f: bool = false; // explicit type annotation

    println!("t: {t}, f: {f}");

    // Character type
    let c = 'z';
    let z: char = 'ℤ';

    println!("c: {c}, z: {z}");

    // Compound type: tuple
    let x: (i32, f64, u8) = (500, 6.4, 1);

    let five_hundred = x.0;
    let six_point_four = x.1;
    let one = x.2;

    println!("The value of five_hundred is: {five_hundred}");
    println!("The value of six_point_four is: {six_point_four}");
    println!("The value of one is: {one}");

    // Compound type: array (fixed-size, same element type)
    let a: [i32; 5] = [1, 2, 3, 4, 5];
    let first = a[0];
    let second = a[1];

    println!("first: {first}, second: {second}");
}

// Functions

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

// if Expressions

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

// Loops

fn loops() {
    // `loop` repeats forever until `break`; `break value` returns a result.
    let mut counter = 0;

    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2;
        }
    };

    println!("The result is: {result}");

    // `for` iterates over a collection.
    let a = [10, 20, 30, 40, 50];

    for element in a {
        println!("the value is: {element}");
    }

    // `while` repeats as long as a condition holds.
    let mut number = 3;

    while number != 0 {
        println!("{number}!");
        number -= 1;
    }

    println!("LIFTOFF!!!");
}
