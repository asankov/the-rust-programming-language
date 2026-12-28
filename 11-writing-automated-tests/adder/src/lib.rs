pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

pub fn add_two(x: u64) -> u64 {
    x + 2
}

pub fn greet(name: &str) -> String {
    format!("Hello, {}", name)
}

pub fn panic_if_too_big(i: i32) {
    if i > 100 {
        panic!("Too big!!!");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exploration() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }

    #[test]
    fn test_add_two() {
        let result = add_two(3);
        assert_eq!(result, 5);
    }

    #[test]
    fn test_greeting() {
        let greeting = greet("Sarah");
        assert!(greeting.contains("Sarah"), "Greeting did not contain name, value was [{}]", greeting);
    }

    #[test]
    #[should_panic(expected = "Too big")]
    fn test_panic() {
        panic_if_too_big(1000);
    }

    #[test]
    fn test_that_use_result() -> Result<(), String> {
        let result = add_two(2);

        if result == 4 {
            Ok(())
        } else {
            Err(String::from("Two plus two does not equal four."))
        }
    }

    #[test]
    // this means ignore unless we run the tests with --ignored (run only ignored tests) or --include-ignored (run all tests including ignored ones) flag
    #[ignore]
    fn another() {
        panic!("yee-haw");
    }
}
