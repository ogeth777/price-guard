# Price Guard Soroban workspace

This directory contains the Rust/Soroban contract for the Price Guard hackathon MVP.

- Contract source: `contracts/price_guard/src/lib.rs`
- Oracle interfaces: `contracts/price_guard/src/oracle.rs`
- Unit tests: `contracts/price_guard/src/test.rs`

From this directory:

```bash
cargo test
stellar contract build
```

The optimized contract is written to `target/wasm32v1-none/release/price_guard.wasm`.

See the repository-root [README](../../README.md) for the deployed Testnet contract ID, transaction hashes, oracle addresses, demo server and submission checklist.
