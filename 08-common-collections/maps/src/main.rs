use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();

    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);
    // this overrides the previous value
    scores.insert(String::from("Yellow"), 100);
    // this will write 110 only is the Yello key does not exist yet
    scores.entry(String::from("Yellow")).or_insert(110);

    let score = scores.entry(String::from("Yellow")).or_insert(110);
    // this will add 1 to the value whatever it is
    *score += 1;

    let score = scores.get(&String::from("Blue")).copied().unwrap_or(0);
    println!("score is {}", score);

    let score = scores.get(&String::from("Green")).copied().unwrap_or(0);
    println!("score is {}", score);

    for (key, value) in scores {
        println!("Score of {} is {}", key, value);
    }

    let field_name = String::from("Favorite color");
    let field_value = String::from("Blue");

    let mut map = HashMap::new();
    map.insert(field_name, field_value);
    // field_name and field_value are invalid at this point
}
