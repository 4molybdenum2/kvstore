#![deny(missing_docs)]
//! This is a public KvStore instance for storing key value pairs

use ::std::collections::HashMap;

/// The `KvStore` stores string key/value pairs.
///
/// Key/value pairs are stored in a `HashMap` in memory and not persisted to disk.
#[derive(Default)]
pub struct KvStore {
    store: HashMap<String, String>,
}

impl KvStore {
    /// Creates a new KvStore instance
    pub fn new() -> KvStore {
        KvStore {
            store: HashMap::new(),
        }
    }

    /// Sets a ket value pair to our KvStore instance
    pub fn set(&mut self, k: String, v: String) {
        self.store.insert(k, v);
    }

    /// Gets the value of the key from our KvStore instance
    ///
    /// Returns None if k doesn't exists
    pub fn get(&mut self, k: String) -> Option<String> {
        self.store.get(&k).cloned()
    }

    /// Removes a key value pair from our KvStore instance
    pub fn remove(&mut self, k: String) {
        self.store.remove(&k);
    }
}
