fn main() {
    basic_enums();
    enums_with_data();
    message_enum();
    coin_match();
    option_match();
    catch_all();
    if_let();
}

// === 1. Basic enums ===
// A value is exactly one of a fixed set of variants, namespaced with `::`.
enum IpAddrKind {
    V4,
    V6,
}

fn route(_ip_kind: IpAddrKind) {}

fn basic_enums() {
    route(IpAddrKind::V4);
    route(IpAddrKind::V6);
}

// === 2. Enums with data ===
// Variants can carry data, and each variant can hold different types.
enum IpAddrEnum {
    V4(String),
    V6(String),
}

enum IpAddrTyped {
    V4(u8, u8, u8, u8),
    V6(String),
}

fn enums_with_data() {
    for addr in [
        IpAddrEnum::V4(String::from("127.0.0.1")),
        IpAddrEnum::V6(String::from("::1")),
    ] {
        match addr {
            IpAddrEnum::V4(s) => println!("V4: {s}"),
            IpAddrEnum::V6(s) => println!("V6: {s}"),
        }
    }

    for addr in [
        IpAddrTyped::V4(127, 0, 0, 1),
        IpAddrTyped::V6(String::from("::1")),
    ] {
        match addr {
            IpAddrTyped::V4(a, b, c, d) => println!("{a}.{b}.{c}.{d}"),
            IpAddrTyped::V6(s) => println!("{s}"),
        }
    }
}

// === 3. Mixed variants and methods ===
// One enum can mix unit, struct-like, and tuple variants.
// `impl` adds methods; inside, `self` is whichever variant it is.
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

impl Message {
    fn call(&self) {
        match self {
            Message::Quit => println!("Quit"),
            Message::Move { x, y } => println!("Move to ({x}, {y})"),
            Message::Write(text) => println!("Write: {text}"),
            Message::ChangeColor(r, g, b) => println!("ChangeColor: ({r}, {g}, {b})"),
        }
    }
}

fn message_enum() {
    Message::Quit.call();
    Message::Move { x: 1, y: 2 }.call();
    Message::Write(String::from("hello")).call();
    Message::ChangeColor(255, 0, 0).call();
}

// === 4. match on enums ===
// `match` must cover every variant; `Quarter(state)` binds the inner value.
#[derive(Debug)]
enum UsState {
    Alabama,
    Alaska,
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

fn value_in_cents(coin: &Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("State quarter from {state:?}!");
            25
        }
    }
}

fn coin_match() {
    for coin in [
        Coin::Penny,
        Coin::Nickel,
        Coin::Dime,
        Coin::Quarter(UsState::Alabama),
        Coin::Quarter(UsState::Alaska),
    ] {
        println!("{}", value_in_cents(&coin));
    }
}

// === 5. Option<T> ===
// Rust has no null: `Some(T)` or `None`. `Option<T>` is not a `T`, so it
// must be matched (unwrapped) before use.
fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}

fn option_match() {
    println!("{:?} {:?}", plus_one(Some(5)), plus_one(None));
}

// === 6. Catch-all patterns ===
// `_` matches anything not listed above it.
fn catch_all() {
    let dice_roll = 9;
    match dice_roll {
        1 => println!("one"),
        3 => println!("three"),
        _ => println!("other"),
    }
}

// === 7. if let ===
// Shorthand for a `match` that cares about one pattern; `else` is the catch-all.
fn if_let() {
    let config_max = Some(3u8);
    if let Some(max) = config_max {
        println!("max is {max}");
    }

    let mut count = 0;
    for coin in [Coin::Penny, Coin::Quarter(UsState::Alabama), Coin::Dime] {
        if let Coin::Quarter(state) = coin {
            println!("State quarter from {state:?}!");
        } else {
            count += 1;
        }
    }
    println!("non-quarter count: {count}");
}
