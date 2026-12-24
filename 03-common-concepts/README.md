# Chapter 3. Common Programming Concepts

## Scalar types

Rust has 4 scalar types: integers, floating-point numbers, Booleans and characters.

A character is 4 bytes and represents a Unicode scalar value.

## Compound types

Rust has 2 compound types: tuples and arrays.

This is a tuple of 3 elements of different types:

```rust
let tup: (i32, f64, u8) = (500, 6.4, 1);
```

We can destructure a tuple value like this:

```rust
let (x, y, z) - tup;
```

or get a single element like this:

```rust
let x = tup.0;
let y = tup.1;
let z = tup.2;
```

Arrays are of fixed sizes and allocated on the stack:

```rust
let a = [1, 2, 3, 4, 5];

// or type-annotated:

let a: [i32, 5] = [1, 2, 3, 4, 5];
```

```rust
let a = [3; 5];
// is the same as
let a = [3, 3, 3, 3, 3];
```

## Expressions

```rust
{
    let x = 3;
    x + 1;
}
```

is an expressions that evaluates to `4`.
Hence we can use it like this:

```rust
let y = {
    let x = 3;
    x + 1
}
```

and `y` will be equal to `4`.

Expressions do not end in a semicolon.

Same applies to function bodies:

This is valid:

```rust
fn fn_with_return_value() -> i32 {
    return 5;
}
```

so is:

```rust
fn fn_with_return_value2() -> i32 {
    5
}
```

❌ but not:

```rust
fn_with_return_value() -> i32 {
    5;
}
```

## if let

`if` a statement, so we can use it on the right side of a `let` statement to assign an outcome to a variable:

```rust
let condition = true;
let number = if condition { 5 } else { 6 };
```

## loops

Rust has 3 types of loops: `loop`, `while` and `for`.

`loop` means loop forever:

```rust
fn main() {
    loop {
        println!("again!");
    }
}
```

We can use break to exit a loop:

```rust
fn main() {
    let mut counter = 0;

    loop {
        counter += 1
        
        if counter == 10 {
            break
        }
    }
    
}
```

and even to return a value from the loop:

```rust
fn main() {
    let mut counter = 0;

    let result = loop {
        counter += 1
        
        if counter == 10 {
            break counter * 2;
        }
    };
}
```

We can label loops:

```rust
fn main() {
    let mut count = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("End count = {count}");
}
```

While loops are written like this:

```rust
let mut number = 3;
    while number != 0 {
        println!("{}", number);

        number -= 1;
    }

    println!("LIFTOFF!");
```

And for loop like this:

```rust
let a = [10, 20, 30, 40, 50];

for element in a {
    println!("The value is: {}", element);
}
```
