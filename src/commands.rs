use std::collections::HashMap;

pub struct Command {
    pub example: String,
    pub description: String,
    pub args_num: usize,
    pub func: fn(&Command, &[String]) -> Result<(), String>,
}

#[allow(unused)]
impl Command {
    fn print_description(&self) {
        println!("description: {}", self.description);
    }

    fn print_help(&self) {
        println!("use: {}", self.example);
    }
}

pub type Commands = HashMap<&'static str, Command>;


// init_commands apenas devolve o hashmap com todos os comandos
// existentes, servindo como fonte de verdade
pub fn init_commands() -> Commands {
    let mut commands: Commands = HashMap::new();

    commands.insert(
        "add",
        Command {
            example: String::from("add <name> <URL> \n\nadd foo http://x.com"),
            description: String::from("add a rss feed to the database"),
            args_num: 2,
            func: add_run,
        }
    );

    commands
}

// execute recebe os argumentos e faz o match com o comando
pub fn execute(args: &[String]) -> Result<(), String> {
    if args.len() == 0 {
        return Err(String::from("error: insufficient args"))
    } 

    let command_name: &str = &args[0];

    let commands = init_commands();

    let command = commands.get(command_name);

    match command {
        Some(c) => {
            let result = (c.func)(&c, &args[1..]);

            match result {
                Ok(()) => (),
                Err(e) => {
                    eprintln!("error: {e}");
                    c.print_help();
                },
            }
        },
        None => println!("error: inexistent command")
    }
    
    Ok(())
}

fn add_run(command: &Command, args: &[String]) -> Result<(), String> {

    if args.len() != command.args_num {
        Err(String::from("insufficient args"))
    } else {
        Ok(())
    }
}
