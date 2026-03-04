#![allow(dead_code)] // Due to criterion we need this to avoid warnings.

use criterion::Criterion;
use std::time::Duration;

mod suites;

fn main() {
    let mut c = Criterion::default()
        // Configure defaults before overriding with args.
        .warm_up_time(Duration::from_millis(500))
        .measurement_time(Duration::from_secs(1))
        .configure_from_args();

    suites::bench_kvs(&mut c);
    suites::bench_kvs_get(&mut c);
    c.final_summary();
}