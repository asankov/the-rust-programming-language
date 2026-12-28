// Convert strings to Pig Latin. The first consonant of each word is moved to the end of the word and ay is added,
// so first becomes irst-fay. Words that start with a vowel have hay added to the end instead (apple becomes apple-hay).
// Keep in mind the details about UTF-8 encoding!

fn main() {
    println!("{}", to_pig_latin(&String::from("first")));
    println!("{}", to_pig_latin(&String::from("apple")));
}

fn to_pig_latin(s: &String) -> String {
    let mut chars = s.chars();

    let Some(first) = chars.next() else {
        return String::from("");
    };

    let rest = chars.as_str();

    if matches!(first, 'a' | 'e' | 'i' | 'o' | 'u') {
        format!("{}-hay", s)
    } else {
        format!("{}-{}ay", rest, first)
    }
}
