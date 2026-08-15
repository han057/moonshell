#[allow(unused_imports)]
use std::io::{self, Write};

const EXIT: &str = "exit";
const ECHO: &str = "echo";
const TYPE: &str = "type";
const BUILTIN_COMMANDS: [&str; 3] = [EXIT, ECHO, TYPE];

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
        } else if command.starts_with(TYPE) {
            let lookup_command = &command[1 + TYPE.len()..];
            if BUILTIN_COMMANDS.contains(&lookup_command) {
                println!("{} is a shell builtin", lookup_command);
            } else {
                println!("{}: command not found", lookup_command.trim());
            }
        } else if command.starts_with(ECHO) {
            let end_idx = ECHO.len();
            let output_text = &command[1 + end_idx..];
            println!("{}", output_text);
            continue;
        } else {
            println!("{}: command not found", command.trim());
            io::stdout().flush().unwrap();
        }
    }
}
