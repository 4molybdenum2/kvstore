#![deny(missing_docs)]
//! KvStore with offset-based index + compaction

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::{KvsError, Result};
use std::{
    fs::{File, OpenOptions},
    io::{BufRead, BufReader, BufWriter, Seek, SeekFrom, Write},
    path::PathBuf,
};

use super::KvsEngine;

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

#[derive(Clone, Copy)]
struct LogPointer {
    offset: u64,
    len: u64,
}



/// The `KvStore` stores string key/value pairs.
///
/// Key/value pairs are stored in a `HashMap` in memory and not persisted to disk.
pub struct KvStore {
    store: HashMap<String, LogPointer>,
    log_path: PathBuf,
    writer: BufWriter<File>,
    reader: BufReader<File>,
    current_offset: u64,
    log_bytes: usize,
}

impl KvStore {
     /// Open a new file
    pub fn open(path: impl Into<PathBuf>) -> Result<KvStore> {
        let dir = path.into();
        std::fs::create_dir_all(&dir)?;

        let log_path = dir.join("kvs.log");

        // The entire concept of this bitcask type store is built on the fact that the entire data can be held in memory in a hashmap
        let mut store = HashMap::new();

        // Initial offset is 0, everytime we see a command and the size of the command we increase the offset by size bytes
        let mut offset = 0u64;

        if log_path.exists() {
            // Reading the log file line by line might not be efficient (?)
            // Need to think about a different architecture which might make this faster
            let file = File::open(&log_path)?;
            let reader = BufReader::new(file);

            for line in reader.lines() {
                let line = line?;
                let bytes = line.as_bytes().len() as u64 + 1;

                let cmd: LogCommand = serde_json::from_str(&line)?;

                // We only need to store Set and Remove commands, since Get commands do not change the data in any fashion
                match cmd {
                    LogCommand::Set { key, .. } => {
                        store.insert(key, LogPointer { offset, len: bytes });
                    }
                    LogCommand::Remove { key } => {
                        store.remove(&key);
                    }
                }

                offset += bytes;
            }
        }

        // Open writer to file and append new log commands to the file store
        let writer = BufWriter::new(
            OpenOptions::new()
                .create(true)
                .append(true)
                .open(&log_path)?,
        );

        // Technically we need to keep only the reader open since we must be processing read heavy workloads for our system.
        // We can close the writer after every write call
        // Additionally we can provide the user with a customization option where we can write on every flush or we run a background thread
        // and flush every 5 seconds or other threshold to save the data
        let reader = BufReader::new(
            OpenOptions::new()
            .read(true)
            .open(&log_path)?,
        );

        Ok(KvStore {
            store,
            log_path,
            writer,
            reader,
            current_offset: offset,
            log_bytes: offset as usize,
        })
    }

    
    
    fn should_compact(&self) -> bool {
        const COMPACT_THRESHOLD: usize = 1 * 1024 * 1024;
        self.log_bytes > COMPACT_THRESHOLD && self.log_bytes > self.store.len() * 64
        // heuristic
    }

    fn compact(&mut self) -> Result<()> {
        let temp_path = self.log_path.with_extension("compact");

        let mut new_store = HashMap::new();
        let mut new_offset = 0u64;
        let mut new_writer = BufWriter::new(File::create(&temp_path)?);

        let mut old_file = File::open(&self.log_path)?;

        for (key, pointer) in &self.store {
            old_file.seek(SeekFrom::Start(pointer.offset))?;

            let mut reader = BufReader::new(&old_file);
            let mut line = String::new();
            reader.read_line(&mut line)?;

            let cmd: LogCommand = serde_json::from_str(&line)?;

            if let LogCommand::Set { value, .. } = cmd {
                let new_cmd = LogCommand::Set {
                    key: key.clone(),
                    value,
                };

                let serialized = serde_json::to_string(&new_cmd)?;
                let bytes = serialized.as_bytes().len() as u64 + 1;

                writeln!(new_writer, "{}", serialized)?;

                new_store.insert(
                    key.clone(),
                    LogPointer {
                        offset: new_offset,
                        len: bytes,
                    },
                );

                new_offset += bytes;
            }
        }

        new_writer.flush()?;
        new_writer.get_ref().sync_all()?;

        // Close current writer
        self.writer.flush()?;
        let _ = &self.writer;
        let _ = &self.reader;

        std::fs::rename(&temp_path, &self.log_path)?;

        self.writer = BufWriter::new(OpenOptions::new().append(true).open(&self.log_path)?);
        self.reader = BufReader::new(OpenOptions::new().read(true).open(&self.log_path)?);
        
        self.store = new_store;
        self.current_offset = new_offset;
        self.log_bytes = new_offset as usize;

        Ok(())
    }
}


impl KvsEngine for KvStore {
    /// Sets a ket value pair to our KvStore instance
    fn set(&mut self, k: String, v: String) -> Result<()> {
        let cmd = LogCommand::Set {
            key: k.clone(),
            value: v,
        };

        let serialized = serde_json::to_string(&cmd)?;
        let bytes = serialized.as_bytes().len() as u64 + 1;
        let offset = self.current_offset;

        writeln!(self.writer, "{}", serialized)?;
        self.writer.flush()?;

        self.store.insert(k, LogPointer { offset, len: bytes });

        self.current_offset += bytes;
        self.log_bytes += bytes as usize;

        if self.should_compact() {
            self.compact()?;
        }

        Ok(())
    }
    
    /// Removes a key value pair from our KvStore instance
    fn remove(&mut self, k: String) -> Result<()> {
        if self.store.remove(&k).is_none() {
            return Err(KvsError::KeyNotFound);
        }

        let cmd = LogCommand::Remove { key: k };

        let serialized = serde_json::to_string(&cmd)?;
        let bytes = serialized.as_bytes().len() as u64 + 1;

        writeln!(self.writer, "{}", serialized)?;
        self.writer.flush()?;

        self.current_offset += bytes;
        self.log_bytes += bytes as usize;

        if self.should_compact() {
            self.compact()?;
        }

        Ok(())
    }


    /// Gets the value of the key from our KvStore instance
    ///
    /// Returns None if k doesn't exists
    fn get(&mut self, k: String) -> Result<Option<String>> {
        let pointer = match self.store.get(&k) {
            Some(p) => *p,
            None => return Ok(None),
        };

        let mut line = String::new();
        self.reader.seek(SeekFrom::Start(pointer.offset))?;
        self.reader.read_line(&mut line)?;

        let cmd: LogCommand = serde_json::from_str(&line)?;

        match cmd {
            LogCommand::Set { value, .. } => Ok(Some(value)),
            _ => Ok(None),
        }
    }

}
