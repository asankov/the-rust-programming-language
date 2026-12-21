# Chapter 2. Programming a Guessing Game

## std

We import the input/output library `io` from the [standard library](https://doc.rust-lang.org/stable/std/prelude/index.html):

```rust
use std:io;
```

## variables

We use `let` to create variables:

```rust
let apples = 5;
```

Variables are immutable by default.
We make the mutable by the `mut` keyword:

```rust
let mut bananas = 5;
```

## ::

`::new` means that we call the `new` method on the `String` type.

## io::stdin()

`io::stdin()` (or `std::io::stdin()`) returns an instance of [`std::io::Stdin`](https://doc.rust-lang.org/stable/std/io/struct.Stdin.html) which is a type that represents a handle to the standard input of our terminal.

## references

The `read_line` function on `Stdin` gets the input of the user and stores it into whatever we provide it.

We call it like this:

```rust
io::stdin()
  .read_line(&mut guess)
```

since we want to store it into the `guess` string.

We use `&` since we want to pass a reference to the `guess` string.

And we use `mut` since references are immutable by default.

`read_line` will append to that value, it not override it.

## handling failures

`read_line` returns `Result` which has either `Ok` or `Err`.
We need to check if we have an error and `expect` does that.
It returns te ok value if there is such or it fails the program with the error and the message we provided.

## range

We can create inclusive range at both ends like this `start..=end`.

`1..=100` means from 1 to 100 inclusive.
