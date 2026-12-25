fn main() {
    let s1 = String::from("hello");
    let s2 = s1; // at this point, s1 is no longer valid, since it has been borrowed

    // println!("{}, world!", s1); // this is a compile-time error
    // error[E0382]: borrow of moved value: `s1`
    //  --> src/main.rs:5:28
    //   |
    // 2 |     let s1 = String::from("hello");
    //   |         -- move occurs because `s1` has type `String`, which does not implement the `Copy` trait
    // 3 |     let s2 = s1;
    //   |              -- value moved here
    // 4 |
    // 5 |     println!("{}, world!", s1);
    //   |                            ^^ value borrowed here after move
    //   |
    // help: consider cloning the value if the performance cost is acceptable

    let mut s = String::from("hello");
    s = String::from("ahoy"); // at this point, Rust will clear the "hello" string from the heap since it's no longer used.

    println!("{}, world!", s);

    let s1 = String::from("hello");
    let s2 = s1.clone();

    println!("s1 = {}, s2 = {}", s1, s2);
    // both s1 and s2 are valid, since we used the clone method that clones both the heap and staack data
    // NOTE: this may be an expensive operation.

    let x = 5;
    let y = x;

    println!("x = {}, y = {}", x, y);
    // this does work, since x is a simple scalar type (i32), it lives entirely on the stack and it implements the Copy trait
    // clone-ing is just copying the stack value

    let s = String::from("hello");

    takes_ownership(s); // s's value moves into the function, so it is no longer valid after that call

    // print!("{}", s); // doesn't work

    let s1 = String::from("hello");

    // The & creates a reference.
    // This is like a pointer, but it's guaranteed to be present.
    let len = calculate_length(&s1);

    println!("The length of '{}' is {}.", s1, len);

    let mut s = String::from("Hello");

    // we need to explicitly specify we are creating a mutable reference
    change2(&mut s);

    let s = String::from("hello world");
    let y = String::from("helloworld");

    println!("First word of {} is {}", s, first_word(&s));
    println!("First word of {} is {}", y, first_word(&y));
}

fn takes_ownership(some_string: String) {
    println!("{}", some_string)
} // some_string is freed at the end of the function and `drop` is called.

fn calculate_length(s: &String) -> usize {
    s.len()
}

fn change(some_string: &String) {
    // some_string.push_str(", world");
    // does not work, as it is a reference and cannot be modified
    //
    // cannot borrow *some_string as mutable, as it is behind a & reference
    // some_string is a & reference, so it cannot be borrowed as mutable (rustc E0596)
}

// this does work, because now we have specified the reference is mutable
fn change2(some_string: &mut String) {
    some_string.push_str(", world");
}

fn first_word(s: &String) -> &str {
    for (i, &item) in s.as_bytes().iter().enumerate() {
        if item == b' ' {
            return &s[..i]
        }
    }

    &s[..]
}
