use std::env;
use std::process;

use minigrep::Config;

fn main() {
    // Pass the arguments iterator directly into Config::build
    let config = Config::build(env::args()).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    // Run the application and catch any file-reading errors
    if let Err(e) = minigrep::run(config) {
        eprintln!("Application error: {e}");
        process::exit(1);
    }
}

