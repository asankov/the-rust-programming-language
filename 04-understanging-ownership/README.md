# Chapter 4. Understanding Ownership

Rust has the concept of ownership which allows it to manage memory efficiently without needing a Garbage Collector
or developers manually allocating and freeing memory.

```rust
{                                  // s is not valid here as not yet defined
    let s = String::from("hello"); // s is valid from this point forward
    // do things with s here
}                                  // s is now out ot scope, and is no longer valid
```

The `String` type is a dynamic, mutable, heap-allocated string.
It is different than the hardcoded literals we used so far, since it's size is not known at compile time and it can also change.

There's a special `drop` function that Rust automatically calls when variables go out of scope.
The implementer of the type can write special logic there for freeing the memory.

See [ownership/src/main.rs](ownership/src/main.rs) for an example.

Since `s1` is no longer valid, Rust only needs to free `s2`.
There is no risk of double freeing of memory.

## References

If we want to temporary give ownership to a variable to another function, but still keep using the variable after that, we need do use references, e.g. borrowing.

```rust
fn main() {
    let s1 = String::from("hello");

    let len = calculate_length(&s1); 
    // we provide a reference to s1
    // variable is temporary owned by calculate_length

    // afterwards, ownership to s1 is back here and we can use it again
    println!("The lenght of '{}' is {}", s1, len);
}

// we specify we'll receive a reference here
fn calculate_length(s: &String) -> usize {
    s.len()
}
```

We can only have a single mutable reference in scope.
This is to prevent data races.

```rust
let mut s = String::from("hello");

let r1 = &mut s;
let r2 = &mut s; // this will not compile

println!("{r1}, {r2}");
```

We also cannot have a mutable reference if we already have immutable ones:

```rust
let mut s = String::from("hello");

let r1 = &s; // no problem
let r2 = &s; // no problem
let r3 = &mut s; // BIG PROBLEM

println!("{r1}, {r2}, and {r3}");
```

But it's ok if the references differ in scope:

```rust
let mut s = String::from("hello");

let r1 = &s; // no problem
let r2 = &s; // no problem
println!("{r1} and {r2}");
// Variables r1 and r2 will not be used after this point.

let r3 = &mut s; // no problem
println!("{r3}");
```

## Dangling references

The Rust compiler will not let us create a dangling references, e.g. reference to something that doesn't exist anymore.

```rust
fn dangle() -> &String { // dangle returns a reference to a String

    let s = String::from("hello"); // s is a new String

    &s // we return a reference to the String, s
} // Here, s goes out of scope and is dropped, so its memory goes away.
  // Danger!
```

To fix the compiler error we need to do something like return the `String` directly:

```rust
fn no_dangle() -> String {
    let s = String::from("hello");

    s
}
```
