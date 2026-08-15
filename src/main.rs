#[allow(unused_imports)]
use std::io::{self, Write};

const EXIT:&str = "exit";

fn main() {
    // TODO: Uncomment the code below to pass the first stage
    loop {
        let mut input = String::new();
        print!("$ ");
        io::stdout().flush().unwrap();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        if EXIT == input.trim() {
            break;
        }

        println!("{}: command not found", input.trim());
        io::stdout().flush().unwrap();
    }
}
