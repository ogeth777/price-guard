# Hackathon submission criteria audit

This is a project evidence checklist, not an official DoraHacks ruling or a guarantee of placement.

| Criterion | Evidence and honest status |
| --- | --- |
| Working Stellar smart contract | **Implemented on Stellar Testnet.** Price Guard `CCI54PCZUTMUYYOOVWDUI4NR2EETRHYX44ESASJYNVQS7VKDQVCDNAAH`; LendingGuard `CDMFIOZ6GZYF7KHLDDJAFMWFMFQ4LYS4B2VAELGMW6TTZE6EWKTRKBHK`. |
| Multi-oracle aggregation | **Implemented.** Reflector, Chainlink and RedStone BTC/USD quotes are normalized to 8 decimals and aggregated with a median. |
| Freshness and dispersion protection | **Implemented.** The report exposes `Safe`, `Stale`, `Dispersion` or `Invalid`, source timestamps, deviation and thresholds. The MVP uses 100 bps and 7,200 seconds; these are Testnet settings, not a production risk recommendation. |
| Composable DeFi integration | **Implemented as an example, not an adopted protocol.** LendingGuard calls the pinned Price Guard and returns a median only for a validated fresh `Safe` report. `INTEGRATION.md` documents the target-user integration and error handling; it is not a complete lending protocol. |
| Verifiable configuration | **Implemented.** `PriceGuard.config()` and `LendingGuard.config()` expose compile-time pins. Explicit entrypoints reject substituted addresses with `InvalidOracle` and `InvalidAddress`; LendingGuard also enforces pinned risk thresholds and rejects non-pinned report thresholds with `InvalidReport`. |
| Consumer risk-policy hardening | **Implemented and deployed on Testnet.** LendingGuard enforces pinned 100 bps / 7,200 second thresholds instead of trusting report-supplied values; regression tests cover inflated and deflated thresholds. |
| Real on-chain evidence | **Implemented.** Current Price Guard invocations are Successful in ledgers `6530625`–`6530626`; hardened LendingGuard invocations are Successful in ledgers `6538370` and `6538372`; deployment upload/create transactions and read-only negative simulations are recorded in `demo/onchain-current.json`. |
| Tests and reproducible builds | **Implemented in source and CI workflow.** Both optimized Wasm builds were reproduced locally with deployed hashes. The local full Rust suite passed with resource limits: 22/22 tests (14 LendingGuard + 8 Price Guard). GitHub Actions runs the full Rust suite, Wasm builds and dashboard/offline/config checks. |
| Live dashboard and config verification | **Implemented and published.** Local and public `/api/config` returned `configVerification.status=verified` with matching pins and thresholds; `/api/guard`, `/api/lending-guard`, and `/api/lending-guard?mode=oracles` returned HTTP 200 during verification. Simulation responses include `submitted: false`. The public Vercel deployment and CI were checked after the server/dashboard update. |
| Offline fixture demo | **Included in source.** `public/offline.html` provides Safe, Stale, Dispersion, Invalid and malformed-Safe fixtures with expected consumer outcomes. It is explicitly synthetic and not RPC or on-chain evidence; `npm run check:dashboard` checks all five scenarios. |
| Demo video | **Included.** `demo/price-guard-demo.mp4` is a captioned 30-second demo generated from historical RPC snapshots; it is not represented as a recording of a submitted transaction. |
| Submission documentation | **Included.** `README.md`, `SUBMISSION.md`, `DORAHACKS_SUBMISSION.md`, `demo/README.md`, and the current machine-readable manifest document scope, limitations, IDs and transaction evidence. |
| Mainnet / production integration | **Not claimed.** Other networks and configurations require a separately reviewed redeployment and fresh invocation evidence. |
| Real-world adoption | **Not claimed.** LendingGuard is deployed consumer example code, not evidence of adoption by another protocol. |
| DoraHacks approval or guaranteed placement | **Not independently verified and not claimed.** Any user-reported approval remains separate from this technical checklist. |

## Public links

- Repository: https://github.com/ogeth777/price-guard
- Dashboard: https://price-guard-dashboard.vercel.app
- Offline fixture demo (synthetic; not on-chain evidence): https://price-guard-dashboard.vercel.app/offline.html
- Integration guide: https://github.com/ogeth777/price-guard/blob/main/INTEGRATION.md
- Current evidence: `demo/onchain-current.json`
