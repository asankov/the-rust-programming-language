use std::{env, error::Error, fs, process};

use minigrep::{SearchOptions, search};

fn main() {
    let config = Config::build(env::args()).unwrap_or_else(|err| {
        eprintln!("Error parsing arguments: {}", err);
        process::exit(1);
    });

    if let Err(e) = run(config) {
        eprintln!("Application error: {}", e);
        process::exit(1);
    }
}

// Box<dyn Error> means that we'll return something that implements Error, but we don't know what exactly.
// dyn stands for dynamic
fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.filepath)?;

    let search_options = SearchOptions {
        ignore_case: config.ignore_case,
    };

    let results = search(&config.query, &contents, &search_options);

    for line in results {
        println!("{}", line);
    }

    Ok(())
}

pub struct Config {
    pub query: String,
    pub filepath: String,
    pub ignore_case: bool,
}

impl Config {
    fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        args.next();

        let query = match args.next() {
            Some(arg) => arg,
            None => return Err("query string not provided"),
        };
        let filepath = match args.next() {
            Some(arg) => arg,
            None => return Err("filepath not provided"),
        };

        let ignore_case = env::var("IGNORE_CASE").is_ok();

        Ok(Config {
            query,
            filepath,
            ignore_case,
        })
    }
}
