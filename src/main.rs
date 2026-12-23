use std::{env, io};
use std::io::IsTerminal;
use std::process::exit;

enum ArgErr {
    NotPassed,
    Failed,
}

fn main() {
    let mut args: Vec<String> = env::args().collect();
    if io::stdin().is_terminal() && args.len() <= 1 {
        print_usage(&args);
        exit(1);
    }

    let help_set = get_option(&args, "-h", "--help");
    if let Ok(_) = help_set {
        print_usage(&args);
        exit(0);
    }

    let item_amount = if io::stdin().is_terminal() {
        args.pop()
    } else {
        let mut buf = String::new();
        let res = {
            let stdin = io::stdin();
            stdin.read_line(&mut buf)
        };
        match res {
            Ok(_) => Some(buf),
            Err(_) => None
        }
    };

    let amount: u32 = match item_amount {
        Some(a) => {
            match a.trim().parse::<u32>() {
                Ok(v) => v,
                Err(_) => {
                    print_usage(&args);
                    exit(1);
                }
            }
        }
        None => {
            print_usage(&args);
            exit(1);
        }

    };

    let stack_size = match get_option(&args, "-s", "--size") {
        Ok(x) => x,
        Err(e) => match e {
            ArgErr::NotPassed => 64,
            ArgErr::Failed => {
                print_usage(&args);
                exit(1);
            }
        }
    };

    let [stack, items] = total_to_stack(stack_size, amount);
    println!("{} stacks and {} items", stack, items);
}

fn print_usage(args: &Vec<String>) {
    println!("Usage: {} [<Options>] [Item amount]", args[0]);
    println!("Options");
    println!("\t-s, --size\tChange the size of a stack [Default: 64]");
    println!("\t-h, --help\tDisplay this help message");
}

fn get_option(args: &Vec<String>, short: &str, long: &str) -> Result<u32, ArgErr> {
    for (idx, arg) in args.iter().enumerate() {
        if arg == short || arg == long {
            return match get_arg(args.get(idx+1)) {
                Ok(v) => Ok(v),
                Err(_) => Err(ArgErr::Failed)
            }
        }
    }

    Err(ArgErr::NotPassed)
}

// Takes and optional string and either parses it to a u32, returns a NotPassed error if there is no argument or returns a Failed error if the parsing fail
fn get_arg(arg: Option<&String>) -> Result<u32, ArgErr> {
    match arg {
        Some(v) => {
            let parsed_arg = v.parse::<u32>();
            match parsed_arg {
                Ok(x) => Ok(x),
                Err(_) => Err(ArgErr::Failed),
            }
        }
        None => Err(ArgErr::NotPassed),
    }
}

// Calculates how many stacks of stack_size total is and return an array of tow elements with the first being the number of stacks and the second being the rest.
fn total_to_stack(stack_size: u32, total: u32) -> [u32; 2] {
    [total / stack_size, total % stack_size]
}
