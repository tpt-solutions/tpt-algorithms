// SPDX-License-Identifier: MIT OR Apache-2.0
//! Benchmarks for `tpt-algo-routing` (Clarke-Wright savings and full solve).

#![allow(missing_docs)]
// Bench setup aborts on invalid fixtures; a panic here is the desired failure mode.
#![allow(clippy::expect_used)]

use tpt_algo_routing::{clarke_wright_savings, solve, Config, Customer, Problem};
use tpt_algo_synth_data::routing::cvrp_uniform;
use tpt_benchmark::{black_box, layers, tpt_bench, tpt_bench_group, Bencher};

/// A feasible uniform CVRP instance with `n` customers on a 100 x 100 square.
fn problem(n: usize) -> Problem {
    let instance = cvrp_uniform(42, n, 100.0, 20).expect("valid CVRP parameters");
    let customers = instance
        .customers
        .iter()
        .map(|c| Customer::new(c.x, c.y, f64::from(c.demand)))
        .collect();
    Problem::new(instance.depot, f64::from(instance.capacity), customers)
        .expect("generated instance is feasible")
}

#[tpt_bench_group]
#[layers(WallClock)]
mod routing_clarke_wright {
    use super::*;

    #[tpt_bench(args = [50, 200, 500])]
    fn savings(b: &mut Bencher, n: usize) {
        let p = problem(n);
        b.iter(|| black_box(clarke_wright_savings(black_box(&p))));
    }
}

#[tpt_bench_group]
#[layers(WallClock)]
mod routing_solve {
    use super::*;

    #[tpt_bench(args = [50, 200, 500])]
    fn solve_instance(b: &mut Bencher, n: usize) {
        let p = problem(n);
        let config = Config::default();
        b.iter(|| black_box(solve(black_box(&p), &config)));
    }
}

tpt_benchmark::main!(routing_clarke_wright, routing_solve);
