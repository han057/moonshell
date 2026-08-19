use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command as CommandProcess, Stdio};
use std::{env, fs};

use crate::CommandOutcome::{Continue, Exit};

const EXIT: &str = "exit";
const ECHO: &str = "echo";
const TYPE: &str = "type";
const BUILTIN_COMMANDS: [&str; 3] = [EXIT, ECHO, TYPE];

struct InputCommand<'a> {
    command: &'a str,
    arguments: Vec<&'a str>,
    env_path: &'a str,
}

enum CommandOutcome {
    Continue,
    Exit(i32),
}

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

        let input_command = build_input_command(&input, &path).expect("Invalid input");
        if is_builtin_command(input_command.command) {
            match handle_builtin_command(&input_command) {
                Exit(code) => std::process::exit(code),
                _ => continue,
            }
        }

        let (exists, path) = is_command_in_env_path(input_command.command, input_command.env_path)
            .expect("Error trying to execute");
        if exists {
            handle_external_command(&input_command);
            continue;
        }
        println!("{}: command not found", input_command.command);
        io::stdout().flush().unwrap();
    }
}

fn build_input_command<'a>(input: &'a str, path: &'a str) -> Result<InputCommand<'a>, io::Error> {
    let full_command: Vec<&str> = input.split_whitespace().collect();
    if full_command.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "No input"));
    }

    Ok(InputCommand {
        command: full_command[0],
        arguments: full_command[1..].to_vec(),
        env_path: path,
    })
}

fn is_builtin_command(command: &str) -> bool {
    BUILTIN_COMMANDS.contains(&command)
}

fn handle_builtin_command(input_command: &InputCommand) -> CommandOutcome {
    if EXIT == input_command.command {
        return CommandOutcome::Exit(0);
    }

    if TYPE == input_command.command {
        get_type(input_command).unwrap();
    } else if ECHO == input_command.command {
        println!("{} ", input_command.arguments.join(" "));
    }
    CommandOutcome::Continue
}

fn handle_external_command(input_command: &InputCommand) {
    let output = CommandProcess::new(input_command.command)
        .args(&input_command.arguments)
        .output()
        .expect("Failed to execute {}");
    print!("{}", String::from_utf8_lossy(&output.stdout));
}

fn get_type(input_command: &InputCommand) -> Result<(), io::Error> {
    if input_command.arguments.is_empty() {
        println!("Type command require a command paramterer");
        return Ok(());
    }

    let lookup_command = &input_command
        .arguments
        .first()
        .expect("Can't take the first argument");

    if is_builtin_command(lookup_command) {
        println!("{} is a shell builtin", lookup_command);
        return Ok(());
    }

    let (exists, path) = is_command_in_env_path(lookup_command, input_command.env_path)?;
    if exists {
        println!("{} is {}", lookup_command, path.display());
        return Ok(());
    }

    println!("{}: not found", lookup_command);
    Ok(())
}

fn is_command_in_env_path(command: &str, env_path: &str) -> Result<(bool, PathBuf), io::Error> {
    let env_dirs = env_path.split(":");
    for dir in env_dirs {
        let entries = fs::read_dir(dir)?;
        for entry in entries {
            let entry = entry?;
            let path = entry.path();
            if path.ends_with(command) && is_executable(&path)? {
                return Ok((true, path));
            }
        }
    }

    Ok((false, PathBuf::from("")))
}

fn is_executable(path: &PathBuf) -> io::Result<bool> {
    fs::metadata(path).map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}
