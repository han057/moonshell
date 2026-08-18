use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::{env, fs};

const EXIT: &str = "exit";
const ECHO: &str = "echo";
const TYPE: &str = "type";
const BUILTIN_COMMANDS: [&str; 3] = [EXIT, ECHO, TYPE];

fn main() {
    // TODO: Uncomment the code below to pass the first stage
    let path = env::var("PATH").unwrap_or_else(|_| "/usr/bin/".to_string());

    loop {
        let mut input = String::new();
        print!("$ ");
        io::stdout().flush().unwrap();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        let full_command: Vec<&str> = input.split_whitespace().collect();
        let command = full_command[0].trim();

        if EXIT == command {
            break;
        } else if TYPE == command {
            get_type(full_command, &path).unwrap();
        } else if ECHO == command {
            let output_text = &full_command[1..];
            println!("{}", output_text.join(" "));
            continue;
        } else {
            println!("{}: command not found", command.trim());
            io::stdout().flush().unwrap();
        }
    }
}

fn get_type(full_command: Vec<&str>, env_path: &str) -> Result<(), io::Error> {
    if full_command.len() < 2 {
        println!("Type command require a command paramterer");
        return Ok(());
    }
    let command = full_command[1];
    if BUILTIN_COMMANDS.contains(&command) {
        println!("{} is a shell builtin", command);
        return Ok(());
    }

    let env_dirs = env_path.split(":");
    for dir in env_dirs {
        let entries = fs::read_dir(dir)?;
        for entry in entries {
            let entry = entry?;
            let path = entry.path();

            if path.is_file()
                && path.ends_with(command)
                && let Ok(metadata) = fs::metadata(&path)
            {
                let mode = metadata.permissions().mode();
                if mode & 0o111 != 0 {
                    println!("{} is {}", command, path.display());
                    return Ok(());
                }
            }
        }
    }

    println!("{}: not found", command);
    Ok(())
}
