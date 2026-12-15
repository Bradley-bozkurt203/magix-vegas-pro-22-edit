//! Minimal command-line interface for the Magix Vegas Pro 22 Edit helper binary.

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
    "Magix Vegas Pro 22 Edit v1.7.22 - Windows helper\n\
     \n\
     USAGE:\n\
         magix-vegas-pro-22-edit-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Magix Vegas Pro 22 Edit\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Magix Vegas Pro 22 Edit and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
