# Price Guard Soroban workspace

This directory contains the Rust/Soroban contract for the Price Guard hackathon MVP.

- Price Guard source: `contracts/price_guard/src/lib.rs`
- Oracle interfaces: `contracts/price_guard/src/oracle.rs`
- Price Guard unit tests: `contracts/price_guard/src/test.rs`
- LendingGuard source: `contracts/lending_guard/src/lib.rs`
- LendingGuard tests: `contracts/lending_guard/src/test.rs` — includes pinned-address substitution and `config()` coverage.

From this directory:

```bash
cargo test
stellar contract build
```

The optimized contracts are written to `target/wasm32v1-none/release/price_guard.wasm` and `target/wasm32v1-none/release/lending_guard.wasm`. `PriceGuard.config()` exposes the compile-time oracle and risk pins; `LendingGuard.config()` exposes its compile-time guard and oracle pins. The explicit entrypoints reject substituted addresses with `InvalidOracle` and `InvalidAddress`, respectively.

See the repository-root [README](../../README.md) for the deployed Testnet contract IDs, transaction hashes, oracle addresses, static evidence dashboard and submission checklist.
