# Publish order

Written for: maintainers.

Publishing order for the crates.io release of the `tpt-algo-*` crates. Dependencies must be on crates.io before the crates that use them, so the order below is required.

## Order

Tier 1: no internal dependencies. These can be published in any order among themselves.

1. `tpt-algo-consensus` (`crates/tpt-algo-consensus`)
2. `tpt-algo-fraud` (`crates/tpt-algo-fraud`)
3. `tpt-algo-orderbook` (`crates/tpt-algo-orderbook`)
4. `tpt-algo-routing` (`crates/tpt-algo-routing`)
5. `tpt-algo-soc` (`crates/tpt-algo-soc`)
6. `tpt-algo-swarm` (`crates/tpt-algo-swarm`)

Tier 2: depends on all six Tier 1 crates. Publish only after every Tier 1 crate is live and visible in the crates.io index.

7. `tpt-algo-cli` (`crates/tpt-algo-cli`, binary `tpt`)

Not published (`publish = false` or excluded from the workspace):

- `internal/tpt-algo-math-core`, `internal/tpt-algo-geometry`, `internal/tpt-algo-synth-data`, `internal/tpt-algo-bindings-core`
- `crates/tpt-algo-py` (maturin), `crates/tpt-algo-wasm` (wasm-pack)
- `benches/` (`tpt-algo-benches`)

## Commands

Dry run for each crate, in order:

```sh
cargo publish --dry-run -p tpt-algo-consensus
cargo publish --dry-run -p tpt-algo-fraud
cargo publish --dry-run -p tpt-algo-orderbook
cargo publish --dry-run -p tpt-algo-routing
cargo publish --dry-run -p tpt-algo-soc
cargo publish --dry-run -p tpt-algo-swarm
cargo publish --dry-run -p tpt-algo-cli
```

Real publish, same order. Do not run until the blocker below is resolved:

```sh
cargo publish -p tpt-algo-consensus
cargo publish -p tpt-algo-fraud
cargo publish -p tpt-algo-orderbook
cargo publish -p tpt-algo-routing
cargo publish -p tpt-algo-soc
cargo publish -p tpt-algo-swarm
# wait until all six appear in the crates.io index, then:
cargo publish -p tpt-algo-cli
```

## Dry-run status

Last run: 2026-12-29, workspace version `0.0.2`, clean git tree.

| Crate | Dry run |
|---|---|
| tpt-algo-consensus | passed |
| tpt-algo-fraud | passed |
| tpt-algo-orderbook | passed |
| tpt-algo-routing | passed |
| tpt-algo-soc | passed |
| tpt-algo-swarm | passed |
| tpt-algo-cli | passed (verified against the registry copies of the six Tier 1 crates) |

## Blocker: version 0.0.2 is already published

The crates.io index already lists `0.0.2` for all seven crates. The workspace version (`[workspace.package] version` in the root `Cargo.toml`) is also `0.0.2`, so a real publish would be rejected as already uploaded. `cargo publish --dry-run` does not check this, so the passing dry runs above do not catch it.

Resolve before publishing, by one of:

- Bump the workspace version (for example to `0.0.3`, or `0.1.0` if the crates are ready to leave 0.x). Let release-plz do this via the release PR, or bump by hand.
- Or confirm that the existing `0.0.2` releases are the intended release and nothing needs publishing.

## Checklist (from `docs/release.md`)

- [ ] Version bumped past the published `0.0.2`
- [ ] `cargo deny check` and `cargo audit` pass
- [ ] `cargo package --list -p <crate>` shows only intended files
- [ ] `cargo publish --dry-run -p <crate>` passes for all seven crates, in order
- [ ] Tier 1 published, index updated, then `tpt-algo-cli`
