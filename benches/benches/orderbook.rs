// SPDX-License-Identifier: MIT OR Apache-2.0
//! Benchmarks for `tpt-algo-orderbook` (event application and matching).

#![allow(missing_docs)]

use tpt_algo_orderbook::{Event, OrderBook, Price, Side};
use tpt_algo_synth_data::order_flow::{limit_orders, Side as FlowSide};
use tpt_benchmark::{black_box, layers, tpt_bench, tpt_bench_group, Bencher, Throughput};

/// Synthetic event stream: mostly limit adds, with every tenth event a market order that crosses the book.
fn events(n: usize) -> Vec<Event> {
    limit_orders(11, n, 10_000, 50, 100)
        .into_iter()
        .enumerate()
        .map(|(i, order)| {
            let id = i as u64 + 1;
            let side = match order.side {
                FlowSide::Bid => Side::Bid,
                FlowSide::Ask => Side::Ask,
            };
            if i % 10 == 9 {
                Event::Execute {
                    id,
                    side,
                    qty: order.qty,
                }
            } else {
                Event::Add {
                    id,
                    side,
                    price: Price(order.price_ticks),
                    qty: order.qty,
                }
            }
        })
        .collect()
}

#[tpt_bench_group]
#[layers(WallClock)]
mod orderbook_apply {
    use super::*;

    #[tpt_bench(args = [10_000, 100_000])]
    fn apply(b: &mut Bencher, n: usize) {
        let stream = events(n);
        b.throughput(Throughput::Elements(n as u64));
        b.iter(|| {
            let mut book = OrderBook::new();
            for event in &stream {
                black_box(book.apply(*event).is_ok());
            }
            black_box(book.stats())
        });
    }
}

tpt_benchmark::main!(orderbook_apply);
