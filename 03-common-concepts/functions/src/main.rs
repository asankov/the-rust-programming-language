fn main() {
    println!("Hello, world!");

    another_function();
    func_with_parameters(5);
    expressions();
    println!("The value of the func is {}", fn_with_return_value());
    println!("The value of the func is {}", fn_with_return_value2());
}

fn another_function() {
    println!("Another function!");
}

fn func_with_parameters(x: i32) {
    println!("The value of x is {}", x);
}

fn expressions() {
    let y = {
        let x = 3;
        x + 1
    };

    println!("The value of y is {}", y)
}

fn fn_with_return_value() -> i32 {
    return 5;
}

fn fn_with_return_value2() -> i32 {
    5
}
