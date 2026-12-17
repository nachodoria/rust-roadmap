// Tuple structs: fields are accessed by position (.0, .1, .2) instead of name.
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);

// Structs group related, named data together into a custom type.
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        // Field init shorthand: `username` instead of `username: username`.
        username,
        email,
        sign_in_count: 1,
    }
}

// `#[derive(Debug)]` lets us print the struct with the `{:?}` format specifier.
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn has_nonzero_width(&self) -> bool {
        self.width > 0
    }
}

// Struct methods can be split across multiple `impl` blocks.
impl Rectangle {
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}

fn main() {
    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);

    println!("Black color: ({}, {}, {})", black.0, black.1, black.2);
    println!("Origin point: ({}, {}, {})", origin.0, origin.1, origin.2);

    let user1 = build_user(
        String::from("someone@example.com"),
        String::from("someusername123"),
    );

    // Struct update syntax: `..user1` fills in any fields not set explicitly,
    // moving ownership of user1's non-Copy fields (like `username`) into user2.
    let user2 = User {
        email: String::from("another@example.com"),
        ..user1
    };

    println!(
        "user2 -> username: {}, email: {}, active: {}, sign_in_count: {}",
        user2.username, user2.email, user2.active, user2.sign_in_count
    );

    rectangle_example();
}

fn rectangle_example() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    println!("rect1 is {rect1:?}");

    println!(
        "The area of the rectangle is {} square pixels.",
        rect1.area()
    );

    if rect1.has_nonzero_width() {
        println!("The rectangle has a nonzero width; it is {}", rect1.width);
    }

    let rect2 = Rectangle {
        width: 10,
        height: 40,
    };

    println!("Can rect1 hold rect2? {}", rect1.can_hold(&rect2));
}
