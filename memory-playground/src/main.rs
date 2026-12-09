mod commands;
// mod utils;

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("Memory Playground");
        println!("Usage: cargo run -- <command>");
        println!("\nAvailable commands:");
        println!("  ownership");
        println!("  borrowing");
        println!("  mutable-borrowing");
        println!("  slices");
        println!("  heap");
        println!("  vector");
        println!("  clone");
        return;
    }
    let command = &args[1];

    match command.as_str(){
        "ownership" => commands::ownership::run(),
        "borrowing" => commands::borrowing::run(),
        "mutable-borrowing" => commands::mutable_borrowing::run(),
        "slices" => commands::slices::run(),
        "heap" => commands::heap::run(),
        "vector" => commands::vectors::run(),
        "clone" => commands::cloning::run(),

        _ => {
            println!("Unknown command: {command}");
            println!("Run 'cargo run' to see available commands.");
        }
    }
}
