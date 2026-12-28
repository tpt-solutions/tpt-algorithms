# Changelog

All notable changes to `tpt-algo-benches` are documented in this file.

This crate is internal (`publish = false`) and is never released, so entries
describe workspace changes only.

## [Unreleased]

### Changed

- Benchmarks now use `tpt-benchmark` (pinned git revision, not on crates.io) instead of
  Criterion. Criterion pulled in `ciborium` (Apache-2.0 only), which the dependency policy
  bans. Benchmark IDs changed to the `tpt-benchmark` naming, for example
  `soc_ekf::ekf/2_000` and `routing_solve::solve_instance/500`. Results from earlier Criterion
  runs are not directly comparable.
- Sampling is adaptive in `tpt-benchmark`, so the per-group `sample_size` settings are gone.
- `.github/workflows/bench.yml` uploads `target/tpt-benchmark/` as the `benchmarks-<sha>` artifact.

### Added

- `primitives` Criterion benchmark: `SplitMix64::next_u64` and `sample_variance`
  over 10,000 values.
- Per-crate Criterion targets: `soc` (EKF), `fraud` (isolation forest fit and
  scoring), `orderbook` (event application), `routing` (Clarke-Wright and solve at
  50, 200 and 500 customers), `swarm` (avoidance steps and grid A*) and `consensus`
  (seeded replica simulation). Inputs come from `tpt-algo-synth-data`.
- `.github/workflows/bench.yml`: weekly and manually dispatched Criterion run that
  uploads `target/criterion/` as an artifact.

### Changed

- Criterion upgraded from 0.5 to 0.8 (workspace dependency).
- `bench.yml` uploads its results with `actions/upload-artifact` v7.
