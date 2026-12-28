# Chapter 10. Generic Types, Traits and Lifetimes

## Generic Types

Generics are implemented via monomorphization, which means that at compile-time the compile creates specific types for all the generic ones we used.
This leads to slower compile times, but NO performance penalty at runtime.

This code:

```rust
let integer = Some(5);
let float = Some(5.0);
```

becomes *something* like this:

```rust
enum Option_i32 {
    Some(i32),
    None,
}

enum Option_f64 {
    Some(f64),
    None,
}

let integer = Option_i32::Some(5);
let float = Option_f64::Some(5.0);
```

## Traits

Traits are similar to interfaces in other languages.

They can also be used to specify shared behaviour of generic types, e.g. limit the types you can use in place of a generic one.

## Lifetimes

Lifetimes ensure that references are valid for as long as we need them to be.

This code is not valid because x goes out of scope, while r continues to reference it:

```rust
fn main() {
    let r;
    {
        let x = 5;
        r = &x;
    }
    println!("r: {r}");
}
```

The compile-time errors is:

```
x does not live long enough
borrowed value does not live long enough (rustc E0597)
```

This implementation of function that returns the longest of two strings is also not valid:

```rust
fn main() {
    let string1 = String::from("abcd");
    let string2 = "xyz";

    let result = longest(string1.as_str(), string2);
    println!("The longest string is {result}");
}

fn longest(x: &str, y: &str) -> &str {
    if x.len() > y.len() { x } else { y }
}
```

The compile-time error is:

```console
$ cargo run
   Compiling chapter10 v0.1.0 (file:///projects/chapter10)
error[E0106]: missing lifetime specifier
 --> src/main.rs:9:33
  |
9 | fn longest(x: &str, y: &str) -> &str {
  |               ----     ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `x` or `y`
help: consider introducing a named lifetime parameter
  |
9 | fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
  |           ++++     ++          ++          ++

For more information about this error, try `rustc --explain E0106`.
error: could not compile `chapter10` (bin "chapter10") due to 1 previous error
```

Neither the compiler, nor we know whether the result borrows from `x` or `y`, hence the error.

We fix this by providing the lifetimes:

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y } 
}
```

This is how we tell the compiler "the return value will live at least as long as both x and y do".
By doing this, we didn't change the lifetime of any of the values, we just told the compiler what it needs to accept.
This is now part of the signature of the function.

We can also use lifetimes in structs (in fact, we NEED to do that when we put reference fields in structs).

There are a few rules the compiler checks that allow us to write fewer lifetimes (these were added post v1 and were not there in the beginning):

- **First rule:** The compiler assign one lifetime for each input parameter,

  ```rust
  fn foo(x: &i32)
  fn foo_bar(x: &i32, y: &i32)
  ```

  becomes

  ```rust
  fn foo<'a>(x: &'a i32)
  fn foo_bar<'a, 'b>(x: &'a i32, y: &'b i32)
  ```

- **Second rule:** If there is only one input parameter, it's lifetime is assigned to all output parameters:

  ```rust
  fn foo(x: &i32) -> &i32
  ```

  becomes

  ```rust
  fn foo<'a>(x: &'a i32) -> &'a i32
  ```

  This is why this function is a valid one and it does not require us to add lifetimes:

  ```rust
  fn first_word(s: &str) -> &str {
      let bytes = s.as_bytes();

      for (i, &item) in bytes.iter().enumerate() {
          if item == b' ' {
              return &s[0..i];
          }
      }

      &s[..]
  }
  ```

- **Third rule:** If there are multiple input parameters, but one of them is `&self` or `&mut self` the lifetime of `self` is assigned to all output parameters.

  ```rust
  impl<'a> ImportantExcerpt<'a> {
      fn announce_and_return_part(&self, announcement: &str) -> &str {
          println!("Attention please: {announcement}");
          self.part
      }
  }
  ```

  becomes:

  ```rust
  impl<'a> ImportantExcerpt<'a> {
      fn announce_and_return_part<'a, 'b>(&'a self, announcement: &'b str) -> &'a str {
          println!("Attention please: {announcement}");
          self.part
      }
  }
  ```

  This rule means that we rarely need to add lifetime annotations to methods.



This function that we wrote a while back:

```rust
fn longest(x: &str, y: &str) -> &str
```

is not covered by any of the rules, which is why we needed to explicitly add lifetimes to make the code compile.

### The static lifetime

There is a special `'static` lifetime which means that this value lives for the whole duration of the program.

All string literals are static since they live in the binary and are always available.

```rust
let s: &str = "A static string"
```

becomes

```rust
let s: &'static str = "A static string"
```

Sometimes the compiler would suggest we add a `'static` lifetime to a value, but that is not always the right solution.
Very often teh solution is to fix the code another way.

This is a function that has generics, traits and lifetimes in one place:

```rust
use std::fmt::Display;

fn longest_with_an_announcement<'a, T>(
    x: &'a str,
    y: &'a str,
    ann: T,
) -> &'a str
where
    T: Display,
{
    println!("Announcement! {ann}");
    if x.len() > y.len() { x } else { y }
}
```
