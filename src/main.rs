#[allow(unused_imports)]
use std::io::{self, Write};

const EXIT:&str = "exit";
const ECHO:&str = "echo";

fn main() {
    // TODO: Uncomment the code below to pass the first stage
    loop {
        let mut input = String::new();
        print!("$ ");
        io::stdout().flush().unwrap();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        let command = input.trim();

        if EXIT == command {
            break;
        }

        if command.starts_with(ECHO) {
            let end_idx = ECHO.len();
            let output_text = &command[1 + end_idx..];
            println!("{}", output_text);
            continue;
        }

        println!("{}: command not found", input.trim());
        io::stdout().flush().unwrap();
    }
}
