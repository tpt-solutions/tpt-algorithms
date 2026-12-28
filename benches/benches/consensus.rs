// SPDX-License-Identifier: MIT OR Apache-2.0
//! Benchmarks for `tpt-algo-consensus` (seeded, deterministic simulator only).

#![allow(missing_docs)]
// Bench setup aborts on invalid fixtures; a panic here is the desired failure mode.
#![allow(clippy::expect_used)]

use tpt_algo_consensus::sim::{SimConfig, Simulator};
use tpt_benchmark::{black_box, layers, tpt_bench, tpt_bench_group, Bencher, Throughput};

const TICKS: u64 = 600;

#[tpt_bench_group]
#[layers(WallClock)]
mod consensus_simulate {
    use super::*;

    #[tpt_bench(args = [4, 7])]
    fn simulate(b: &mut Bencher, n: u16) {
        b.throughput(Throughput::Elements(TICKS));
        b.iter(|| {
            let mut sim = Simulator::new(SimConfig::new(n, 2024)).expect("valid config");
            sim.run(TICKS);
            black_box(sim.report())
        });
    }
}

tpt_benchmark::main!(consensus_simulate);
