use clap::{arg, Command};
use std::process::exit;

fn main() {
    let matches = Command::new("kvs")
        .version(env!("CARGO_PKG_VERSION"))
        .author(env!("CARGO_PKG_AUTHORS"))
        .about(env!("CARGO_PKG_DESCRIPTION"))
        .next_line_help(true)
        .propagate_version(true)
        .subcommand_required(true)
        .subcommand(
            Command::new("set")
            .about("set a key to simple kvs")
            .arg(arg!([KEY]).required(true))
            .arg(arg!([VALUE]).required(true)),
        )
        .subcommand(
            Command::new("get")
            .about("get key from simple kvs")
            .arg(arg!([KEY]).required(true)),
        )
        .subcommand(
            Command::new("rm")
            .about("remove key from simple kvs")
            .arg(arg!([KEY]).required(true)),
        )
        .get_matches();

    match matches.subcommand() {
        Some(("set", sub_matches)) => {
            eprintln!("unimplemented");
            exit(1);
        },
         Some(("get", sub_matches)) => {
            eprintln!("unimplemented");
            exit(1);
        },
         Some(("rm", sub_matches)) => {
            eprintln!("unimplemented");
            exit(1);
        },
        _ => unreachable!("Exhausted list of subcommands and subcommand_required prevents `None`"),
    }
    

}