# Changelog

All notable changes to `tpt-algo-swarm` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and
this crate follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
While the version is `0.x`, minor releases may contain breaking changes.

## [Unreleased]

### Changed

- Velocity-obstacle avoidance does less work per tick. Agents and config are validated once per tick instead of once per agent, each candidate's collision scan stops at the first neighbour that rules it out, and neighbours that cannot reach the collision radius within the horizon are skipped. Output is unchanged (bit-identical over 250 seeded scenarios). The 50-agent simulation benchmark drops from 65.7 ms to 35.1 ms.

### Documentation

- README updated for the published release: publication status, install and dependency lines, and the benchmark section.

## [0.0.2](https://github.com/tpt-solutions/tpt-algorithms/compare/tpt-algo-swarm-v0.0.1...tpt-algo-swarm-v0.0.2) - 2026-11-24

### Other

- Merge branch 'master' of https://github.com/tpt-solutions/tpt-algorithms
- update READMEs, CHANGELOGs and dev tooling for phases 19-23
- add validation suites and fixtures for soc, swarm and consensus

## [0.0.1](https://github.com/tpt-solutions/tpt-algorithms/compare/tpt-algo-swarm-v0.0.0...tpt-algo-swarm-v0.0.1) - 2026-11-23

### Other

- release

## [0.0.0](https://github.com/tpt-solutions/tpt-algorithms/releases/tag/tpt-algo-swarm-v0.0.0) - 2026-11-23

### Fixed

- *(fraud,swarm,orderbook)* test imports, swarm avoidance and docs

### Other

- *(swarm)* crates.io metadata, README rewrite and CHANGELOG
- *(swarm)* add runnable doctests and align README sections
- pin LF line endings and add docs.rs metadata for public crates
- Add tpt-algo-swarm crate

### Added

- `VelocityObstacle`: truncated-cone velocity obstacle between two disc-shaped
  agents, with time-to-collision queries.
- `avoid` and `avoid_among`: choose the admissible velocity closest to the
  preferred one, using a deterministic candidate grid and reciprocal
  responsibility (`Responsibility`).
- `Agent`, `AvoidanceConfig` and `Vec2` (`f64`) types.
- `Simulation`: synchronous, lock-step multi-agent stepping (`alloc`).
- `Grid` occupancy grid with `Connectivity` (4- or 8-way) and `find_path`, an A*
  search returning a `GridPath` (`alloc`).
- `no_std` support; `libm` supplies the elementary functions.
- `serde` feature for `Vec2`, `Agent`, `AvoidanceConfig` and `Responsibility`.
- `crossing` example.
- docs.rs metadata (all features, `docsrs` cfg).

### Documentation

- README "Benchmarks" section listing the Criterion benchmarks in
  `benches/benches/swarm.rs`, with the scheduled bench workflow as the
  source of published numbers.
