fn main() {
    let mut v: Vec<i32> = Vec::new();

    v.push(1);
    v.push(2);
    v.push(3);

    let e = &v[2];
    println!("{}", e);

    let opt = v.get(2);
    match opt {
        Some(i) => println!("{}", i),
        None => println!("None"),
    }

    let opt = v.get(100);
    match opt {
        Some(i) => println!("{}", i),
        None => println!("None"),
    }

    // not allowed, since the borrow v[2] on line 8
    // a push to v might move the memory of e and make the code invalid, so this is not allowed
    //
    // v.push(10);
    //
    // println!("{}", e);

    println!("looping");
    for i in &v {
        println!("{}", i);
    }

    println!("looping and mutating");
    for i in &mut v {
        *i *= 2;
    }

    for i in &v {
        println!("{}", i);
    }

}
