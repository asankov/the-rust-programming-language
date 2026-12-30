pub struct SearchOptions {
    pub ignore_case: bool,
}

pub fn search<'a>(
    query: &str,
    contents: &'a str,
    options: &SearchOptions,
) -> impl Iterator<Item = &'a str> {
    let query = if options.ignore_case {
        query.to_lowercase()
    } else {
        query.to_string()
    };

    contents.lines().filter(move |line| {
        if options.ignore_case {
            line.to_lowercase().contains(&query)
        } else {
            line.contains(&query)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_result() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Duct tape.";

        let results: Vec<&str> = search(query, contents, &SearchOptions { ignore_case: false }).collect();
        assert_eq!(vec!["safe, fast, productive."], results);
    }

    #[test]
    fn case_insensitive() {
        let query = "RuSt";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Trust me.";

        let results: Vec<&str> = search(query, contents, &SearchOptions { ignore_case: true }).collect();

        assert_eq!(vec!["Rust:", "Trust me."], results);
    }
}
