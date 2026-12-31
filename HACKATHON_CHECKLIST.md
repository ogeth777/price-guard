# Hackathon submission criteria audit

This is a project evidence checklist, not an official DoraHacks ruling or a guarantee of placement.

| Criterion | Evidence and honest status |
| --- | --- |
| Working Stellar smart contract | **Implemented on Stellar Testnet.** Price Guard `CCI54PCZUTMUYYOOVWDUI4NR2EETRHYX44ESASJYNVQS7VKDQVCDNAAH`; LendingGuard `CDMFIOZ6GZYF7KHLDDJAFMWFMFQ4LYS4B2VAELGMW6TTZE6EWKTRKBHK`. |
| Multi-oracle aggregation | **Implemented.** Reflector, Chainlink and RedStone BTC/USD quotes are normalized to 8 decimals and aggregated with a median. |
| Freshness and dispersion protection | **Implemented.** The report exposes `Safe`, `Stale`, `Dispersion` or `Invalid`, source timestamps, deviation and thresholds. The MVP uses 100 bps and 7,200 seconds; these are Testnet settings, not a production risk recommendation. |
| Composable DeFi integration | **Implemented as an example, not an adopted protocol.** LendingGuard calls the pinned Price Guard and returns a median only for a validated fresh `Safe` report. `INTEGRATION.md` documents the target-user integration and error handling; it is not a complete lending protocol. |
| Verifiable configuration | **Implemented in contract source.** `PriceGuard.config()` and `LendingGuard.config()` expose compile-time pins. Explicit entrypoints reject substituted addresses with `InvalidOracle` and `InvalidAddress`; LendingGuard also enforces pinned risk thresholds and rejects non-pinned report thresholds with `InvalidReport`. |
| Consumer risk-policy hardening | **Implemented and deployed on Testnet.** LendingGuard enforces pinned 100 bps / 7,200 second thresholds instead of trusting report-supplied values; regression tests cover inflated and deflated thresholds. |
| Real on-chain evidence | **Implemented.** Current Price Guard invocations are Successful in ledgers `6530625`–`6530626`; hardened LendingGuard invocations are Successful in ledgers `6538370` and `6538372`; deployment upload/create transactions and real invocation hashes are recorded in `demo/onchain-current.json`. |
| Tests and reproducible builds | **Implemented in source and CI workflow.** Both optimized Wasm builds were reproduced locally with deployed hashes. The local full Rust suite passed with resource limits: 22/22 tests (14 LendingGuard + 8 Price Guard). GitHub Actions runs the full Rust suite, Wasm builds and static dashboard checks. |
| Evidence dashboard | **Implemented in source; publication pending for this revision.** The static dashboard presents contract IDs and direct Stellar Expert transaction links. It does not generate price quotes or require a wallet. Production publication and route checks must be verified after deployment. |
| Submission documentation | **Included.** `README.md`, `SUBMISSION.md`, `DORAHACKS_SUBMISSION.md`, `INTEGRATION.md`, `demo/README.md` and the current machine-readable manifest document scope, limitations, IDs and transaction evidence. |
| Mainnet / production integration | **Not claimed.** Other networks and configurations require a separately reviewed redeployment and fresh real invocation evidence. |
| Real-world adoption | **Not claimed.** LendingGuard is deployed consumer example code, not evidence of adoption by another protocol. |
| DoraHacks approval or guaranteed placement | **Not independently verified and not claimed.** Any user-reported approval remains separate from this technical checklist. |

## Public links

- Repository: https://github.com/ogeth777/price-guard
- Evidence dashboard: https://price-guard-dashboard.vercel.app
- Integration guide: https://github.com/ogeth777/price-guard/blob/main/INTEGRATION.md
- Current evidence: `demo/onchain-current.json`
