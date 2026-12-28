// SPDX-License-Identifier: MIT OR Apache-2.0
//! Benchmarks for `tpt-algo-fraud` (isolation forest).

#![allow(missing_docs)]
// Bench setup aborts on invalid fixtures; a panic here is the desired failure mode.
#![allow(clippy::expect_used)]

use tpt_algo_fraud::{IsolationForest, IsolationForestConfig};
use tpt_algo_synth_data::transactions::transactions;
use tpt_benchmark::{black_box, layers, tpt_bench, tpt_bench_group, Bencher, Throughput};

const ROWS: usize = 5_000;

/// Log-amount feature vectors from synthetic transactions with about 2% anomalies.
fn rows(seed: u64, n: usize) -> Vec<Vec<f64>> {
    transactions(seed, n, 3.0, 0.5, 0.02, 10.0)
        .into_iter()
        .map(|t| vec![t.amount.ln()])
        .collect()
}

fn config() -> IsolationForestConfig {
    IsolationForestConfig::default()
        .with_trees(100)
        .with_seed(7)
}

#[tpt_bench_group]
#[layers(WallClock)]
mod fraud_fit {
    use super::*;

    #[tpt_bench]
    fn trees_100_5k_rows(b: &mut Bencher) {
        let train = rows(1, ROWS);
        b.throughput(Throughput::Elements(ROWS as u64));
        b.iter(|| black_box(IsolationForest::fit(&config(), black_box(&train))));
    }
}

#[tpt_bench_group]
#[layers(WallClock)]
mod fraud_score {
    use super::*;

    #[tpt_bench]
    fn score_samples_5k_rows(b: &mut Bencher) {
        let train = rows(1, ROWS);
        let eval = rows(2, ROWS);
        let forest = IsolationForest::fit(&config(), &train).expect("fit");
        b.throughput(Throughput::Elements(ROWS as u64));
        b.iter(|| black_box(forest.score_samples(black_box(&eval))));
    }
}

tpt_benchmark::main!(fraud_fit, fraud_score);
