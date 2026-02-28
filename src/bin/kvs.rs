use clap::{arg, Command};
use kvs::{AliasedResult, KvStore};
use std::process::exit;
use std::env;

fn main() -> AliasedResult<()> {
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

    // Open store in current working directory
    let current_dir = env::current_dir()?;
    let mut store = KvStore::open(current_dir)?;

    match matches.subcommand() {
        Some(("set", sub)) => {
            let key = sub.get_one::<String>("KEY").unwrap().to_owned();
            let value = sub.get_one::<String>("VALUE").unwrap().to_owned();

            store.set(key, value)?;
            Ok(())
        }

        Some(("get", sub)) => {
            let key = sub.get_one::<String>("KEY").unwrap().to_owned();

            match store.get(key)? {
                Some(value) => println!("{value}"),
                None => println!("Key not found"),
            }

            Ok(())
        }

        Some(("rm", sub)) => {
            let key = sub.get_one::<String>("KEY").unwrap().to_owned();

            if let Err(_) = store.remove(key) {
                eprintln!("Key not found");
                exit(1);
            }

            Ok(())
        }

        _ => unreachable!(),
    }
}