fn main() {
    let mut s = String::new();

    // to_string is implemented by the Display trait.
    let ss = "initial".to_string();

    let mut sss = String::from("initial");
    sss.push_str(" contents");
    sss.push('c');

    let s1 = String::from("Hello, ");
    let s2 = String::from("world!");
    let _s3 = s1 + &s2; // s1 is moved here and can no longer be used. s2 can.
    // this is because + is implemented as
    //  fn add(self, s: &str) -> String
    // this takes ownership of `self`, e.g. `s1`
    // but it only borrows `s`, e.g. `s2` so it can be used afterwards
    // It also uses dereferencing `s[..]` to transform `String` to `&str`.
    // It returns an ownership of the result that goes into `s3`.

    let tic = String::from("tic");
    let tac = String::from("tac");
    let toe = String::from("toe");

    let ttt = format!("{}-{}-{}", tic, tac, toe);

    println!("{}", ttt);

    let hellobg = String::from("Здрасти");
    println!("{}", hellobg.len());

    let hellobg = "Здрасти";
    // println!("{}", &hellobg[0..1]);
    println!("{}", &hellobg[0..2]);

    for c in "Здрасти".chars() {
        println!("{}", c)
    }

    for c in "Здрасти".bytes() {
        println!("{}", c)
    }
}
