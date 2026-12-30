# Price Guard demo assets

- `price-guard-demo.mp4` — captioned demo video generated from RPC snapshots; it is not a recording of a submitted transaction.
- `safe-report.json` — earlier Stellar Testnet `guard_btc()` simulation with a `Safe` report.
- `current-report.json` — current Stellar Testnet simulation. The Chainlink feed is older than the MVP's 2-hour Testnet threshold, so the report is `Stale`.
- `lending-guard-current.json` — live `safe_median()` simulation evidence; the current unsafe report returns `UnsafePrice`.
- `generate_demo.py` — reproducible video generator.

The snapshots are evidence of actual RPC simulations, not mocked prices. Testnet oracle data changes over time. `LendingGuard` returns the median only for `Safe`; for `Stale`, `Dispersion`, or `Invalid`, it returns `UnsafePrice`.

The dashboard exposes the same check as `GET /api/lending-guard`. During the latest verification, the current `Stale` report produced the expected simulated `HostError: Error(Contract, #1)` (`UnsafePrice`); no transaction was submitted.

To regenerate the video:

```bash
python3 -m pip install -r demo/requirements.txt
python3 demo/generate_demo.py
```
