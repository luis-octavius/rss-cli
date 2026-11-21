use std::env;
use std::process;

struct Command {
    command_name: String,
    name: String,
    url: String,
}

fn main() {
    if env::args().count() != 4 {
        eprintln!("Error: less or more than needed args\nuse: rss-reader <nome> <URL>");
        process::exit(1);
    }

    let args: Vec<String> = env::args().collect();

    let command = create_command(args[1].clone(), args[2].clone(), args[3].clone());

    if command.command_name != "add" {
        eprintln!("Error: wrong command\nknow commands: add");
    }

    println!(
        "command: {}, name: {} and url: {}",
        command.command_name, command.name, command.url
    );
}

fn create_command(command_name: String, name: String, url: String) -> Command {
    let command = Command {
        command_name,
        name,
        url,
    };
    command
}
