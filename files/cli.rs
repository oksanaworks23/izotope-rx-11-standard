//! Minimal command-line interface for the Izotope Rx 11 Standard helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Izotope Rx 11 Standard v4.4.9 - Windows helper\n\
     \n\
     USAGE:\n\
         izotope-rx-11-standard-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Izotope Rx 11 Standard\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Izotope Rx 11 Standard and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
