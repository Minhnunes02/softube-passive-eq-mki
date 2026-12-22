//! Minimal command-line interface for the Softube Passive Eq Mki helper binary.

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
    "Softube Passive Eq Mki v2.9.7 - Windows helper\n\
     \n\
     USAGE:\n\
         softube-passive-eq-mki-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Softube Passive Eq Mki\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Softube Passive Eq Mki and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
