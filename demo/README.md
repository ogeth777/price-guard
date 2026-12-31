# Price Guard on-chain evidence

This directory contains real submitted Testnet deployment and invocation records. Historical result values are records of those transactions, not current price quotes. Configuration fields are source-backed Testnet settings, not fresh RPC readings or submitted transactions. No generated price quotes or RPC result snapshots are included.

## Current deployment manifest

- `onchain-current.json` — current pinned Price Guard and hardened LendingGuard deployment manifest. Current Price Guard invocations are Successful in ledgers `6530625`–`6530626`; current hardened LendingGuard invocations are Successful in ledgers `6538370` and `6538372`. The previous consumer deployment and its real invocation evidence are retained under `previous_lending_guard`.

## Historical transaction records

The remaining `onchain-*.json` files preserve earlier real deployment and invocation records for auditability:

- `onchain-guard-hardened.json`
- `onchain-guard.json`
- `onchain-lending-guard-default-hardened.json`
- `onchain-lending-guard-hardened.json`
- `onchain-lending-guard-pinned-default.json`
- `onchain-lending-guard-pinned-oracles.json`
- `onchain-lending-guard-with-oracles.json`
- `onchain-lending-guard.json`

These historical files describe earlier contract deployments, not the current pins in `onchain-current.json`. Contract IDs, WASM upload hashes, contract creation hashes and invocation hashes can be inspected on [Stellar Expert](https://stellar.expert/explorer/testnet). Oracle values and ledger results are historical records, not current price quotes.

`PriceGuard.config()` exposes pinned oracle addresses, output decimals, dispersion and freshness settings; `guard_btc_with_oracles()` rejects substituted oracle addresses with `InvalidOracle`. `LendingGuard.config()` exposes its pinned Price Guard and oracle addresses; both consumer methods reject substitutions with `InvalidAddress`. The consumer returns the median only for a valid, fresh `Safe` report, returns `UnsafePrice` for unsafe reports, rejects malformed Safe reports or non-pinned risk thresholds with `InvalidReport`, and enforces the pinned 100 bps / 7,200 second policy rather than trusting thresholds supplied in the report.

## Verify locally

The static evidence dashboard is available at https://price-guard-dashboard.vercel.app. Run it locally with:

```bash
npm install
npm start
```

Run the static evidence checks and contract tests with:

```bash
npm run check:dashboard
cd contracts/price_guard
cargo test --workspace
```

For the target-user integration pattern and required error handling, see [`INTEGRATION.md`](../INTEGRATION.md).
