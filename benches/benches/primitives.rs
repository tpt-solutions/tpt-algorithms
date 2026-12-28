// SPDX-License-Identifier: MIT OR Apache-2.0
//! Benchmarks for shared internal primitives. Algorithm-level benchmarks are per crate.

#![allow(missing_docs)]

use tpt_algo_math_core::{rng::SplitMix64, stats};
use tpt_benchmark::{black_box, layers, tpt_bench, tpt_bench_group, Bencher};

#[tpt_bench_group]
#[layers(WallClock)]
mod primitives {
    use super::*;

    #[tpt_bench]
    fn splitmix64_next_u64(b: &mut Bencher) {
        let mut rng = SplitMix64::new(1);
        b.iter(|| black_box(rng.next_u64()));
    }

    #[tpt_bench]
    fn sample_variance_10k(b: &mut Bencher) {
        let data = tpt_algo_synth_data::series::random_walk(7, 10_000, 0.0, 1.0);
        b.iter(|| black_box(stats::sample_variance(black_box(&data))));
    }
}

tpt_benchmark::main!(primitives);
