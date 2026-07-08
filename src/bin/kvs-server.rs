use clap::{Parser, ValueEnum};
use kvs::*;
use log::{error, info, warn, LevelFilter};
use std::env::current_dir;
use std::fmt;
use std::fs;
use std::net::SocketAddr;
use std::process::exit;
use std::str::FromStr;

const DEFAULT_LISTENING_ADDRESS: &str = "127.0.0.1:4000";
const DEFAULT_ENGINE: Engine = Engine::Kvs;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None, name = "kvs-server")]
struct Opt {
    #[arg(
        long,
        help = "Sets the listening address",
        value_name = "IP:PORT",
        default_value = DEFAULT_LISTENING_ADDRESS
    )]
    addr: SocketAddr,

    #[arg(
        long,
        help = "Sets the storage engine",
        value_enum,
        value_name = "ENGINE"
    )]
    engine: Option<Engine>,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, ValueEnum)]
enum Engine {
    Kvs,
    Sled,
}

impl fmt::Display for Engine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Engine::Kvs => write!(f, "kvs"),
            Engine::Sled => write!(f, "sled"),
        }
    }
}

impl FromStr for Engine {
    type Err = KvsError;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "kvs" => Ok(Engine::Kvs),
            "sled" => Ok(Engine::Sled),
            _ => Err(KvsError::EngineNotFound),
        }
    }
}

fn main() {
    env_logger::builder()
        .filter_level(LevelFilter::Info)
        .init();

    let mut opt = Opt::parse();

    let res = current_engine().and_then(|curr_engine| {
        if opt.engine.is_none() {
            opt.engine = curr_engine;
        }

        if curr_engine.is_some() && opt.engine != curr_engine {
            error!("Wrong engine!");
            exit(1);
        }

        run(opt)
    });

    if let Err(e) = res {
        error!("{}", e);
        exit(1);
    }
}

fn run(opt: Opt) -> Result<()> {
    let engine = opt.engine.unwrap_or(DEFAULT_ENGINE);

    info!("kvs-server {}", env!("CARGO_PKG_VERSION"));
    info!("Storage engine: {}", engine);
    info!("Listening on {}", opt.addr);

    fs::write(current_dir()?.join("engine"), engine.to_string())?;

    match engine {
        Engine::Kvs => run_with_engine(KvStore::open(current_dir()?)?, opt.addr),
        Engine::Sled => {
            run_with_engine(
                SledKvsEngine::new(sled::open(current_dir()?)?),
                opt.addr,
            )
        }
    }
}

fn run_with_engine<E: KvsEngine>(engine: E, addr: SocketAddr) -> Result<()> {
    let server = KvsServer::new(engine);
    server.run(addr)
}

fn current_engine() -> Result<Option<Engine>> {
    let engine_file = current_dir()?.join("engine");

    if !engine_file.exists() {
        return Ok(None);
    }

    match fs::read_to_string(engine_file)?.parse() {
        Ok(engine) => Ok(Some(engine)),
        Err(e) => {
            warn!("The content of engine file is invalid: {}", e);
            Ok(None)
        }
    }
}