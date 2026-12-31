# Price Guard demo assets

- `price-guard-demo.mp4` — captioned demo video generated from historical RPC snapshots; it is not a recording of a submitted transaction.
- `public/offline.html` — deterministic Safe, Stale, Dispersion, Invalid and malformed-Safe fixture demo; explicitly synthetic and not RPC or on-chain evidence.
- `safe-report.json` — earlier Stellar Testnet `guard_btc()` simulation with a `Safe` report.
- `current-report.json` — historical Stellar Testnet simulation snapshot. The Chainlink feed was older than the MVP's 2-hour Testnet threshold, so that report was `Stale`.
- `lending-guard-current.json` — historical `safe_median()` simulation snapshot; that unsafe report returned `UnsafePrice`.
- `onchain-current.json` — current pinned Price Guard and hardened LendingGuard deployment manifest, on-chain configurations, and real submitted invocations. Current Price Guard invocations are Successful in ledgers `6530625`–`6530626` and returned median `5074748400000` at submission time; current hardened LendingGuard invocations are Successful in ledgers `6538370` and `6538372` and returned median `5089089839205`. The previous consumer deployment is retained under `previous_lending_guard`. Includes clearly marked negative simulations and the consumer's pinned risk-policy checks.
- `onchain-guard-hardened.json` — historical previous Price Guard deployment and real `guard_btc()` invocation, Successful in ledger `6529986`.
- `onchain-lending-guard-pinned-default.json` — historical previous pinned LendingGuard deployment and real `safe_median()` invocation, Successful in ledger `6530475`.
- `onchain-lending-guard-pinned-oracles.json` — historical previous pinned LendingGuard deployment and real explicit-oracle invocation, Successful in ledger `6530477`.
- `onchain-lending-guard-default-hardened.json` — historical previous hardened consumer deployment and real `safe_median()` invocation, Successful in ledger `6530090`.
- `onchain-lending-guard-hardened.json` — historical previous hardened consumer deployment and real explicit-oracle invocation, Successful in ledger `6529990`.
- `onchain-guard.json` — historical real submitted `guard_btc()` invocation, Successful in ledger `6529351`, returned `Safe`.
- `onchain-lending-guard.json` — historical initial real submitted `safe_median()` invocation, Successful in ledger `6529357`, returned median `4966904002341`.
- `onchain-lending-guard-with-oracles.json` — historical real submitted `safe_median_with_oracles()` invocation and deployment hashes, Successful in ledger `6529800`, returned median `4975663628416`.
- `generate_demo.py` — reproducible video generator.

The `safe-report.json`, `current-report.json` and `lending-guard-current.json` files are historical RPC simulation snapshots, not mocked prices. The MP4 is also a historical demo and may show earlier deployment IDs; use `onchain-current.json` and the public dashboard for current IDs. Transaction hashes in the `onchain-*.json` files identify separate real submitted Testnet transactions verified on Stellar Expert; the dashboard itself does not submit transactions. Negative `negative_simulation` objects are explicitly `submitted: false` and are not represented as on-chain transactions. Testnet oracle data changes over time.

`PriceGuard.config()` exposes pinned oracle addresses, output decimals, dispersion and freshness settings; `guard_btc_with_oracles()` rejects substituted oracle addresses with `InvalidOracle`. `LendingGuard.config()` exposes its pinned Price Guard and oracle addresses; both consumer methods reject substitutions with `InvalidAddress`. The consumer returns the median only for a valid, fresh `Safe` report, returns `UnsafePrice` for unsafe reports, rejects malformed Safe reports or non-pinned risk thresholds with `InvalidReport`, and enforces the pinned 100 bps / 7,200 second policy rather than trusting thresholds supplied in the report.

The dashboard exposes the default consumer check as `GET /api/lending-guard` and the explicit-oracle simulation as `GET /api/lending-guard?mode=oracles`, both using RPC simulation and including `submitted: false`. `/api/config` performs read-only RPC simulations of both deployed `config()` functions and reports `configVerification.status` (`verified`, `mismatch`, or `unavailable`) instead of presenting expected constants as verified data. No transaction is submitted by these endpoints; the separate real invocation evidence is in `onchain-current.json` and the historical `onchain-*.json` files. The `/offline.html` page is a separate synthetic fixture demo, not a replacement for these endpoints. Run `npm run check:dashboard` to validate dashboard markers and all five offline fixture scenarios.

To regenerate the video:

```bash
python3 -m pip install -r demo/requirements.txt
python3 demo/generate_demo.py
```
