# Chapter 7. Packages, Crates and Modules

## Crate 

The smalest piece of code `cargo` would run.

A crate can be a library or a binary one.
A binary one has a `src/main.rs` and compiles to an executable.
A library one is imported by other people to reuse the code.

## Package

A bundle of one or more crates.
A package can have only library crate inside, but however much binary crates we want.

A package can have multiple binary crates by placing files in the `src/bin` directory.
Each file is a separate binary crate.

If a package has a `src/lib.rs` file that indicates a library crate, while a `src/main.rs` file indicates a binary crate.

## Use

We can use `use` to bring paths into scope, e.g.

```rust
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
    }
}

use crate::front_of_house::hosting;

pub fn eat_at_restaurant() {
    hosting::add_to_waitlist();
}
```

In this case, it's idiomatic to bring `hosting` in scope and then use `hosting::add_to_waitlist()` instead of bringing `add_to_waitlist` in scope and using just that.
That way it's visible where this function is coming from.

On the other hand, it's idiomatic to bring the whole type when importing structs, enums and other items:

```rust
use std::collections::HashMap;

fn main() {
    let mut map = HashMap::new();
    map.insert(1, 2);
}
```

We can use `as` to create an alias:

```rust
use std::fmt::Result;
// this is an alias
use std::io::Result as IoResult;

fn function1() -> Result {
    // --snip--
}

fn function2() -> IoResult<()> {
    // --snip--
}
```

We can re-export types and properties by using `pub use`:

```rust
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
    }
}

pub use crate::front_of_house::hosting;

pub fn eat_at_restaurant() {
    hosting::add_to_waitlist();
}
```
