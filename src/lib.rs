#![deny(missing_docs)]
//! This is a public KvStore instance for storing key value pairs
use ::std::collections::HashMap;
use failure::{err_msg, Error};
use serde::{Deserialize, Serialize};
use std::{
    fs::{File, OpenOptions},
    io::{BufRead, BufReader, BufWriter, Write},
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
pub struct KvStore {
    store: HashMap<String, String>,
    log_path: PathBuf,
    live_bytes: usize,
    log_bytes: usize,
    writer: BufWriter<File>,
}

impl KvStore {
    /// Open a new file
    pub fn open(path: impl Into<PathBuf>) -> AliasedResult<KvStore> {
        let dir = path.into();
        std::fs::create_dir_all(&dir)?;

        let log_path = dir.join("kvs.log");
        let mut store = HashMap::new();
        let mut live_bytes = 0;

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

            for (k, v) in &store {
                live_bytes += k.len() + v.len();
            }
        }

        let log_bytes = if log_path.exists() {
            std::fs::metadata(&log_path)?.len() as usize
        } else {
            0
        };


        let writer = BufWriter::new(
            OpenOptions::new()
                .create(true)
                .append(true)
                .open(&log_path)?
        );

        Ok(KvStore { 
            store, 
            log_path,
            live_bytes, 
            log_bytes, 
            writer 
        })
    }

    /// Sets a ket value pair to our KvStore instance
    pub fn set(&mut self, k: String, v: String) -> AliasedResult<()> {
        if let Some(old_v) = self.store.insert(k.clone(), v.clone()) {
            // subtract old size
            self.live_bytes -= k.len() + old_v.len();
        }

        // add new size
        self.live_bytes += k.len() + v.len();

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
        let old_v = self.store
            .remove(&k)
            .ok_or_else(|| err_msg("Key not found"))?;

        // subtract live size
        self.live_bytes -= k.len() + old_v.len();

        let cmd = LogCommand::Remove { key: k };
        self.append_log(&cmd)?;

        Ok(())
    }
    
    fn append_log(&mut self, cmd: &LogCommand) -> AliasedResult<()> {

        let serialized = serde_json::to_string(cmd)?;

        // +1 for newline
        let sz = serialized.as_bytes().len() + 1;
        self.log_bytes += sz;

        writeln!(self.writer, "{}", serialized)?;
        self.writer.flush()?;

        // TODO: batch sync later

        if self.should_compact()? {
            // TODO: compact in background thread
            self.compact()?;
        }

        Ok(())
    }

    fn should_compact(&self) -> AliasedResult<bool> {
        const COMPACT_THRESHOLD: u64 = 1 * 1024 * 1024; // 1 MB

        if !self.log_path.exists() {
            return Ok(false);
        }
        let log_size = self.log_bytes as u64;
        let live_size = self.live_bytes as u64;

        Ok(log_size > COMPACT_THRESHOLD && log_size > 2 * live_size)
    }

    fn compact(&mut self) -> AliasedResult<()> {
        let temp_path = self.log_path.with_extension("log.compact");

        let mut new_log_bytes = 0;

        {
            let mut temp_file = File::create(&temp_path)?;

            for (k, v) in &self.store {
                let cmd = LogCommand::Set {
                    key: k.clone(),
                    value: v.clone(),
                };

                let serialized = serde_json::to_string(&cmd)?;
                let sz = serialized.as_bytes().len() + 1;

                new_log_bytes += sz;

                writeln!(temp_file, "{}", serialized)?;
            }

            temp_file.sync_all()?;
        }

        // flush and drop old writer
        self.writer.flush()?;
        let _ = &self.writer;

        std::fs::rename(&temp_path, &self.log_path)?;

        // reopen writer
        self.writer = BufWriter::new(
            OpenOptions::new()
                .append(true)
                .open(&self.log_path)?
        );

        self.log_bytes = new_log_bytes;

        Ok(())
    }

}
