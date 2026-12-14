// Variables and Mutability

fn main() {
    mutability();
    shadowing();
}

//mutabiliuty

fn mutability(){
    let x = 5; //Error: cant change values of INMUTABLE variables
    let mut x = 5;
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");
}

//shadowing 

fn shadowing() {
    let x = 5;

    let x = x + 1;

    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}");
    }

    println!("The value of x is: {x}");
}

//Data Types

//Integer Types
//i8, i16, i32, i64, i128, isize

//Integer literals
//Decimal: 98_222, hexadecimal: 0xff, octal: 0o77, binary: 0b1111_0000, byte (u8 only): b'A'

//Nuemeric Operations

fn numeric_operations() {
    //summation
    let sum = 5 + 10;

    //subtraction
    let difference = 95.5 - 4.3;

    //multiplication
    let product = 4 * 30;

    //division
    let quotient = 56.7 / 32.2;
    let truncated = -5 / 3;

    //remainder
    let remainder = 43 % 5;

    println!("Sum: {sum}, Difference: {difference}, Product: {product}, Quotient: {quotient}, Truncated: {truncated}, Remainder: {remainder}");

    //Boolean Type

    let = true;

    let f: bool = false; //explicitly type annotation

    //character Type

    let c = 'z';
    let z: char = 'ℤ';

    //Compound Types

    let x: (i32, f64, u8) = (500, 6.4, 1);

    let five_hundred = x.0;

    let six_point_four = x.1;

    let one = x.2;

    println!("The value of five_hundred is: {five_hundred}");
    println!("The value of six_point_four is: {six_point_four}");
    println!("The value of one is: {one}");

    //Arrays

    let a: [i32; 5] = [1, 2, 3, 4, 5];
    let first = a[0];
    let second = a[1];
}

//Functions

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

//if Expressions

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

//Loops

fn loops() {
    //LOOP
    let mut counter = 0;

    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2;
        }
    };

    println!("The result is: {result}");


    //FOR LOOP
    let a = [10, 20, 30, 40, 50];

    for element in a {
        println!("the value is: {element}");
    }

    let mut number = 3;

    //WHILE LOOP
    while number != 0 {
        println!("{number}!");

        number -= 1;
    }

    println!("LIFTOFF!!!");
}