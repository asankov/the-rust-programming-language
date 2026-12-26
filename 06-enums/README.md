# Chapter 6. Enums and Pattern Matching

Enums in Rust can have values attached to them in different ways, e.g.

```rust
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
```

## Option

Rust does not have null, and instead it uses the `Option` enum type from the standard library.

`Option<T>` is either a `None` value or `Some(T)`, e.g. some value of `T`.

Everywhere we see a type, e.g. `T` we can assume the value is there and is not null.

## if let vs. match

We can use `if let` for matching a single condition vs. using `match` that needs to match exhaustingly.

```rust
let config_max = Some(5);
if let Some(max) = config_max {
    println!("Max is {}", max)
}
```

instead of:

```rust
let config_max = Some(5);
match config_max {
    Some(max) => println!("Max is {}", max),
    // we need this to match None
    _ => (),
}
```

## let else

We can use `let else` to stay on the happy path, without much verbosity:

```rust
fn describe_state_quarter(coin: Coin) -> Option<String> {
    let Coin::Quarter(state) = coin else {
        return None;
    };

    if state.existed_in(1900) {
        Some(format!("{state:?} is pretty old, for America!"))
    } else {
        Some(format!("{state:?} is relatively new."))
    }
}
```
