# Chapter 8. Common Collections

## Vector

A list of items stored next to each other in memory.

A generic type.

```rust
let v: Vec<i32> = Vec::new();
// or
let v = vec!([1, 2, 3]);
```

We use `push` to push elements to it:

```rust
// vector needs to be mutable to push elements to it
let mut v: Vec<i32> = Vec::new();

v.push(1);
v.push(2);
v.push(3);
```

We can retrieve elements via indexing or `get`:

```rust
let third: &i32 = &v[2];

let third_o: Option<&i32> = v.get(2);
match third_o {
    Some(i) => println!("Third element is {}", i),
    None => println!("Third element does not exist"),
}
```

One gives us the raw value and panics if such element does not exist.
The other gives us an `Option` which allows us to handle the missing element.

We can loop over a vector both mutably and immutably:

```rust
println!("looping");
for i in &v {
    println!("{}", i);
}

println!("looping and mutating");
for i in &mut v {
    *i *= 2;
}
```

Iterating over a vector is always safe due to the borrow checker.

## String

Rust has 2 string types - `str` that is part of the core library, string slice, immutable and values are hardcoded in the final binary.
And `String` which is part of the standard library, and is growable, mutable, owned, UTF-8 encoded string.

`String` is actually a wrapper on top of `Vec<u8>`.

Indexing `String`s is not supported in Rust, since the UTF-8 encoding might mean a `String` is bigger than we thought, e.g.

```rust
let hellobg = String::from("Здрасти");
println!("{}", hellobg.len());
// 14
```

We can subslice strings, but that can crash our program:

```rust
let hellobg = "Здрасти";
// this crashes with:
//  end byte index 1 is not a char boundary; it is inside 'З' (bytes 0..2 of string)
//  note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
// because it cannot properly subslice
println!("{}", &hellobg[0..1]);
// This runs correctly and prints: З
println!("{}", &hellobg[0..2]);
```

Subslicing is not runtime-safe, since we cannot know if the program will crash or run properly for an unknown input.

If we want to iterate a `String` we can use `.chars()` to iterate the actual UTF-8 characters, or `.bytes()` to iterate the actual bytes.

## Tasks

- [x] Given a list of integers, use a vector and return the median (when sorted, the value in the middle position) and mode (the value that occurs most often; a hash map will be helpful here) of the list. - [task-01](./task-01/)
- [x] Convert strings to Pig Latin. The first consonant of each word is moved to the end of the word and ay is added, so first becomes irst-fay. Words that start with a vowel have hay added to the end instead (apple becomes apple-hay). Keep in mind the details about UTF-8 encoding! - [task-02](./task-02/)
- [x] Using a hash map and vectors, create a text interface to allow a user to add employee names to a department in a company; for example, “Add Sally to Engineering” or “Add Amir to Sales.” Then, let the user retrieve a list of all people in a department or all people in the company by department, sorted alphabetically. [task-03](./task-03/)
