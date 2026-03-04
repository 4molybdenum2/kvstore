use criterion::{Criterion};
use kvs::KvStore;
use tempfile::TempDir;

pub fn bench_kvs(c: &mut Criterion) {
    let temp_dir = TempDir::new().unwrap();
    let mut store = KvStore::open(temp_dir.path()).unwrap();

    c.bench_function("set 100k", |b| {
        b.iter(|| {
            for i in 0..100000 {
                let key = format!("key{}", i);
                let value = format!("value{}", i);
                store.set(key, value).unwrap();
            }
        })
    });
}

pub fn bench_kvs_get(c: &mut Criterion) {
    let temp_dir = TempDir::new().unwrap();
    let mut store = KvStore::open(temp_dir.path()).unwrap();

    for i in 0..1000 {
        store.set(format!("key{}", i), "value".to_string()).unwrap();
    }

    c.bench_function("get 100k", |b| {
        b.iter(|| {
            for i in 0..100000 {
                store.get(format!("key{}", i)).unwrap();
            }
        })
    });
}
