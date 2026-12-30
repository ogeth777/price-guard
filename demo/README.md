# Price Guard demo assets

- `price-guard-demo.mp4` — captioned demo video generated from RPC snapshots; it is not a recording of a submitted transaction.
- `safe-report.json` — earlier Stellar Testnet `guard_btc()` simulation with a `Safe` report.
- `current-report.json` — historical Stellar Testnet simulation snapshot. The Chainlink feed was older than the MVP's 2-hour Testnet threshold, so that report was `Stale`.
- `lending-guard-current.json` — historical `safe_median()` simulation snapshot; that unsafe report returned `UnsafePrice`.
- `onchain-guard.json` — real submitted `guard_btc()` invocation, Successful in ledger `6529351`, returned `Safe`.
- `onchain-lending-guard.json` — initial real submitted `safe_median()` invocation, Successful in ledger `6529357`, returned median `4966904002341`.
- `onchain-lending-guard-with-oracles.json` — current real submitted `safe_median_with_oracles()` invocation and deployment hashes, Successful in ledger `6529800`, returned median `4975663628416`.
- `generate_demo.py` — reproducible video generator.

The `safe-report.json`, `current-report.json` and `lending-guard-current.json` files are historical RPC simulation snapshots, not mocked prices. The `onchain-*.json` files are separate real submitted Testnet transactions verified on Stellar Expert; the dashboard itself does not submit transactions. Testnet oracle data changes over time. `LendingGuard` returns the median only for `Safe`; for `Stale`, `Dispersion`, or `Invalid`, it returns `UnsafePrice`.

The dashboard exposes the consumer check as `GET /api/lending-guard` using RPC simulation. Its result depends on the current feed freshness and dispersion; no transaction is submitted by that endpoint. The separate real invocation evidence is in the `onchain-*.json` files.

To regenerate the video:

```bash
python3 -m pip install -r demo/requirements.txt
python3 demo/generate_demo.py
```
