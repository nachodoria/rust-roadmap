fn main() {
    tuple_structs();
    named_structs();
    methods();
}

// === 1. Tuple structs ===
// Fields have no names; access them by position (.0, .1, .2).
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);

fn tuple_structs() {
    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);

    println!("Black color: ({}, {}, {})", black.0, black.1, black.2);
    println!("Origin point: ({}, {}, {})", origin.0, origin.1, origin.2);
}

// === 2. Named-field structs ===
// Group related data under one type; fields are named.
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username, // field init shorthand: same as `username: username`
        email,
        sign_in_count: 1,
    }
}

fn named_structs() {
    let user1 = build_user(
        String::from("someone@example.com"),
        String::from("someusername123"),
    );

    // Struct update syntax: `..user1` fills the remaining fields from user1
    // (moving its non-Copy fields, so user1.username is no longer usable).
    let user2 = User {
        email: String::from("another@example.com"),
        ..user1
    };

    println!(
        "user2 -> username: {}, email: {}, active: {}, sign_in_count: {}",
        user2.username, user2.email, user2.active, user2.sign_in_count
    );
}

// === 3. Methods ===
// `#[derive(Debug)]` enables printing with `{:?}`.
// `impl` attaches methods to a type; `&self` borrows the instance.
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

// A type can have several `impl` blocks.
impl Rectangle {
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}

fn methods() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };
    let rect2 = Rectangle {
        width: 10,
        height: 40,
    };

    println!("rect1 is {rect1:?}");
    println!("Area: {} square pixels", rect1.area());

    if rect1.has_nonzero_width() {
        println!("Nonzero width: {}", rect1.width);
    }

    println!("Can rect1 hold rect2? {}", rect1.can_hold(&rect2));
}
