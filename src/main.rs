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

    let command = Command {
        command_name: Box<String>(args[1]),
        name: args.remove(2),
        url: args.remove(2),
    };

    if command.command_name != "add" {
        eprintln!("Error: wrong command\nknow commands: add");
    }

    println!(
        "command: {}, name: {} and url: {}",
        command.command_name, command.name, command.url
    );
}
