mod cli;
mod error;
mod format;

use std::env;
use std::process::ExitCode;

use cli::{parse_args, Command};
use format::format_wei;

fn main() -> ExitCode {
    let args = env::args().skip(1);
    match parse_args(args) {
        Ok(Command::Help) => {
            print_help();
            ExitCode::SUCCESS
        }
        Ok(Command::Format(cli)) => match format_wei(&cli.amount, cli.decimals) {
            Ok(value) => {
                println!("{value}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("weifmt: {error}");
                ExitCode::from(2)
            }
        },
        Err(error) => {
            eprintln!("weifmt: {error}");
            ExitCode::from(2)
        }
    }
}

fn print_help() {
    println!("weifmt - format wei as an exact ether decimal string");
    println!();
    println!("Usage: weifmt <wei> [--decimals N]");
    println!();
    println!("Options:");
    println!("  --decimals N   decimal places to display (default 18, max 36)");
    println!("  -h, --help     show this help");
}
