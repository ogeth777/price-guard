# Price Guard demo assets

- `price-guard-demo.mp4` — captioned demo video generated from historical RPC snapshots; it is not a recording of a submitted transaction.
- `safe-report.json` — earlier Stellar Testnet `guard_btc()` simulation with a `Safe` report.
- `current-report.json` — historical Stellar Testnet simulation snapshot. The Chainlink feed was older than the MVP's 2-hour Testnet threshold, so that report was `Stale`.
- `lending-guard-current.json` — historical `safe_median()` simulation snapshot; that unsafe report returned `UnsafePrice`.
- `onchain-guard-hardened.json` — current real submitted `guard_btc()` invocation and deployment hashes, Successful in ledger `6529986`, returned `Safe` with feed-reported Chainlink decimals.
- `onchain-lending-guard-pinned-default.json` — current pinned LendingGuard deployment and real submitted `safe_median()` invocation, Successful in ledger `6530475`, returned median `4984090423439` after pinned-address and report validation. Includes the read-only `config()` result and a clearly marked negative-address simulation.
- `onchain-lending-guard-pinned-oracles.json` — current pinned LendingGuard deployment and real submitted `safe_median_with_oracles()` invocation, Successful in ledger `6530477`, returned median `4984090423439` after pinned guard/oracle and report validation.
- `onchain-lending-guard-default-hardened.json` — historical previous hardened consumer deployment and real `safe_median()` invocation, Successful in ledger `6530090`.
- `onchain-lending-guard-hardened.json` — historical previous hardened consumer deployment and real explicit-oracle invocation, Successful in ledger `6529990`.
- `onchain-guard.json` — historical real submitted `guard_btc()` invocation, Successful in ledger `6529351`, returned `Safe`.
- `onchain-lending-guard.json` — historical initial real submitted `safe_median()` invocation, Successful in ledger `6529357`, returned median `4966904002341`.
- `onchain-lending-guard-with-oracles.json` — historical real submitted `safe_median_with_oracles()` invocation and deployment hashes, Successful in ledger `6529800`, returned median `4975663628416`.
- `generate_demo.py` — reproducible video generator.

The `safe-report.json`, `current-report.json` and `lending-guard-current.json` files are historical RPC simulation snapshots, not mocked prices. The transaction hashes in the `onchain-*.json` files identify separate real submitted Testnet transactions verified on Stellar Expert; the dashboard itself does not submit transactions. The `negative_simulation` object in the pinned default evidence is explicitly `submitted: false` and is not represented as an on-chain transaction. Testnet oracle data changes over time.

The pinned `LendingGuard` returns the median only for a valid, fresh `Safe` report; for `Stale`, `Dispersion`, or `Invalid`, it returns `UnsafePrice`, for a malformed Safe report it returns `InvalidReport`, and for substituted guard/oracle addresses it returns `InvalidAddress`. `LendingGuard.config()` exposes the Testnet pins.

The dashboard exposes the default consumer check as `GET /api/lending-guard` and the explicit-oracle simulation as `GET /api/lending-guard?mode=oracles`, both using RPC simulation. `/api/config` exposes the public contract and oracle configuration. No transaction is submitted by these endpoints; the separate real invocation evidence is in the `onchain-*.json` files.

To regenerate the video:

```bash
python3 -m pip install -r demo/requirements.txt
python3 demo/generate_demo.py
```
