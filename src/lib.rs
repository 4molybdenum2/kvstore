#![deny(missing_docs)]
//! This is a public KvStore instance for storing key value pairs
use ::std::collections::HashMap;
use std::{fs::File, io::{BufReader, BufRead}, path::{PathBuf}};
use failure::{Error, err_msg};
use serde::{Serialize, Deserialize};

/// Type alias for Result<T,E> type
pub type AliasedResult<T> = Result<T, Error>;

/// Enum for Commands in WAL Log
#[derive(Serialize, Deserialize)]
pub enum LogCommand {
    /// Set command for Log Command
    Set { 
        /// Key for the serializable struct
        key: String, 
        /// Value for the serializable struct
        value: String 
    },
    /// Remove command for Log Command
    Remove {
        /// Key for the serializable struct
        key: String
    }
}

/// The `KvStore` stores string key/value pairs.
///
/// Key/value pairs are stored in a `HashMap` in memory and not persisted to disk.
#[derive(Default)]
pub struct KvStore {
    store: HashMap<String, String>,
    log_path: PathBuf,
}

impl KvStore {
    /// Open a new file 
    pub fn open(path: impl Into<PathBuf>) -> AliasedResult<KvStore> {
        let dir = path.into();
        std::fs::create_dir_all(&dir)?;

        let log_path = dir.join("kvs.log");
        let mut store: HashMap<String, String> = HashMap::new();

        if log_path.exists() {
            let file = File::open(&log_path)?;
            let reader = BufReader::new(file);

            for line in reader.lines() {
                let line = line?;
                let cmd: LogCommand = serde_json::from_str(&line)?;

                match cmd {
                    LogCommand::Set { key, value } => {
                        store.insert(key, value);
                    }
                    LogCommand::Remove { key } => {
                        store.remove(&key);
                    }
                }
            }
        }

        Ok(KvStore { store, log_path })
    }


    /// Sets a ket value pair to our KvStore instance
    pub fn set(&mut self, k: String, v: String) -> AliasedResult<()> {
        self.store.insert(k.clone(), v.clone());

        let cmd = LogCommand::Set { key: k, value: v };
        self.append_log(&cmd)?;
        
        Ok(())
    }

    /// Gets the value of the key from our KvStore instance
    ///
    /// Returns None if k doesn't exists
    pub fn get(&self, k: String) -> AliasedResult<Option<String>> {
        let v = self.store.get(&k).cloned();
        Ok(v)
    }

    /// Removes a key value pair from our KvStore instance
    pub fn remove(&mut self, k: String) -> AliasedResult<()>{
        self.store
            .remove(&k)
            .ok_or_else(|| err_msg("Key not found"))?;

        let cmd = LogCommand::Remove { key: k };
        self.append_log(&cmd)?;
        
        Ok(())
    }

    fn append_log(&self, cmd: &LogCommand) -> AliasedResult<()> {
        use std::io::Write;
        use std::fs::OpenOptions;

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_path)?;

        let serialized = serde_json::to_string(cmd)?;
        writeln!(file, "{}", serialized)?;

        Ok(())
    }
}
