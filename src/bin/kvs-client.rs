use clap::{Parser, Subcommand};
use kvs::{KvsClient, Result};
use std::net::SocketAddr;
use std::process::exit;

const DEFAULT_LISTENING_ADDRESS: &str = "127.0.0.1:4000";

#[derive(Debug, Parser)]
#[command(version, about, long_about = None, name = "kvs-client")]
struct Opt {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Get the string value of a given string key
    Get {
        /// A string key
        key: String,

        /// Sets the server address
        #[arg(long, default_value = DEFAULT_LISTENING_ADDRESS)]
        addr: SocketAddr,
    },

    /// Set the value of a string key
    Set {
        /// A string key
        key: String,

        /// The string value
        value: String,

        /// Sets the server address
        #[arg(long, default_value = DEFAULT_LISTENING_ADDRESS)]
        addr: SocketAddr,
    },

    /// Remove a given string key
    Rm {
        /// A string key
        key: String,

        /// Sets the server address
        #[arg(long, default_value = DEFAULT_LISTENING_ADDRESS)]
        addr: SocketAddr,
    },
}

fn main() {
    let opt = Opt::parse();

    if let Err(e) = run(opt) {
        eprintln!("{}", e);
        exit(1);
    }
}

fn run(opt: Opt) -> Result<()> {
    match opt.command {
        Command::Get { key, addr } => {
            let mut client = KvsClient::connect(addr)?;
            match client.get(key)? {
                Some(value) => println!("{value}"),
                None => println!("Key not found"),
            }
        }

        Command::Set { key, value, addr } => {
            let mut client = KvsClient::connect(addr)?;
            client.set(key, value)?;
        }

        Command::Rm { key, addr } => {
            let mut client = KvsClient::connect(addr)?;
            client.remove(key)?;
        }
    }

    Ok(())
}