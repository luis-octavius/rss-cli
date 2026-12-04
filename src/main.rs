mod commands;
mod sql;
mod rss;

use commands::execute;
use std::env;
use std::process;

fn main() {
    let raw_args: Vec<String> = env::args().collect();

    if raw_args.len() <= 1 {
        eprintln!("insufficient args");
    }

    let args: &[String] = &raw_args[1..]; 


    let result = execute(args);

    match result {

        Ok(()) => (),
        Err(e) => {
            eprintln!("{}", e);
            process::exit(1);
        }
    }

    process::exit(0);
}
