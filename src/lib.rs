#![deny(missing_docs)]
//! This is a public KvStore instance for storing key value pairs
use ::std::collections::HashMap;
use failure::{err_msg, Error};
use serde::{Deserialize, Serialize};
use std::{
    fs::File,
    io::{Write, BufRead, BufReader},
    path::PathBuf,
};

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
        value: String,
    },
    /// Remove command for Log Command
    Remove {
        /// Key for the serializable struct
        key: String,
    },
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
    pub fn remove(&mut self, k: String) -> AliasedResult<()> {
        self.store
            .remove(&k)
            .ok_or_else(|| err_msg("Key not found"))?;

        let cmd = LogCommand::Remove { key: k };
        self.append_log(&cmd)?;

        Ok(())
    }

    fn append_log(&self, cmd: &LogCommand) -> AliasedResult<()> {
        use std::fs::OpenOptions;
        use std::io::Write;

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_path)?;

        let serialized = serde_json::to_string(cmd)?;
        writeln!(file, "{}", serialized)?;

        if self.should_compact()? {
            self.compact()?;
        }

        Ok(())
    }

    fn should_compact(&self) -> AliasedResult<bool> {
        const COMPACT_THRESHOLD: u64 = 1 * 1024 * 1024; // 1 MB

        if !self.log_path.exists() {
            return Ok(false);
        }

        let metadata = std::fs::metadata(&self.log_path)?;
        let log_size = metadata.len();

        Ok(log_size > COMPACT_THRESHOLD)
    }

    fn compact(&self) -> AliasedResult<()> {
        // naive compaction
        // Create temp file in same directory
        let temp_path = self.log_path.with_extension("log.compact");

        {
            let mut temp_file = File::create(&temp_path)?;

            for (k, v) in &self.store {
                let cmd = LogCommand::Set {
                    key: k.clone(),
                    value: v.clone(),
                };

                let serialized = serde_json::to_string(&cmd)?;
                writeln!(temp_file, "{}", serialized)?;
            }

            // Ensure file contents are flushed to disk
            temp_file.sync_all()?;
        }

        // Atomically replace old log
        std::fs::rename(&temp_path, &self.log_path)?;

        Ok(())
    }
}
