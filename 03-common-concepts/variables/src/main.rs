fn main() {
    let x = 5;
    println!("The value of x is {}", x);

    // ❌: this does not compile, as x is immutable
    // x = 6;

    let mut xx = 5;

    println!("The value of xx is {}", xx);

    // this works now, since xx is mutable
    xx = 6;

    println!("The value of xx is {}", xx);

    let y = 5;

    println!("The value of y is {}", y);

    // this shadows the other y variable
    let y = y + 1;

    println!("The value of y is {}", y);

    {
        // this shadows the variable y in the inner scope ...
        let y = y * 2;
        println!("The value of y in the inner scope is {}", y);
    }

    // ... but does not affect y in the outer scope
    println!("The value of y is {}", y);

    // with shadowing we can also change the type of the variable
    let y = "y is now a string";

    println!("The value of y is {}", y);

    // ❌: not compling: parse() can return multiple types, so we need a type annotation to tell the compiler what we expect
    // let guess = "42".parse().expect("Not a number!");

    // ✅
    let guess: u32 = "42".parse().expect("Not a number!");

    println!("The value of guess is {}", guess);
}
