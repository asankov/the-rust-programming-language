enum IpAddr {
    V4(u8,u8,u8,u8),
    V6(String),
}

enum Message {
    Quit,
    Move {x:i32,y:i32},
    Write(String),
    ChangeColor(i32,i32,i32),
}

#[derive(Debug)]
enum State {
    Alabama,
    Alaska,
    // more ...
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(State),
}

fn value_in_cents(coin: &Coin) -> i32 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("Got a quarter from {:?}", state);
            25
        }
    }
}

fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}

fn process(m: &Message) {
    // here we can handle all kinds of messages
}

fn main() {
    let f = IpAddr::V4(127,0,0,1);
    let s = IpAddr::V6(String::from("::1"));
    println!("Hello, world!");

    println!("{}", value_in_cents(&Coin::Quarter(State::Alabama)));
}
