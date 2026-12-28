struct ImportantReference<'a> {
    // this tells the compiler that part needs to live as long as the struct does
    part: &'a str,
}

fn main() {
    let string1 = String::from("abcd");
    let string2 = "xyz";

    let result = longest(string1.as_str(), string2);
    println!("The longest string is {result}");

    // this is also fine:
    // string1 has a bigger lifetime than string2, but both satisfy the lifetime of the return value,
    // so the compiler allows that
    let string1 = String::from("long string is long");

    {
        let string2 = String::from("xyz");
        let result = longest(string1.as_str(), string2.as_str());
        println!("The longest string is {result}");
    }

    // this code however is NOT fine
    // since result lives longer than string2
    // this will fail with compile-time error
    //
    // let string1 = String::from("long string is long");
    // let result;
    // {
    //     let string2 = String::from("xyz");
    //     result = longest(string1.as_str(), string2.as_str());
    // }
    // println!("The longest string is {result}");

    let novel = "A long time ago, in a galaxy far, far away...";
    let f = novel.split(',').next().unwrap();
    // this is fine, because both i and f go out of scope at the same time
    let i = ImportantReference{part: f};
}

fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
