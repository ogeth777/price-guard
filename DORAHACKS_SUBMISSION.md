# Price Guard — DoraHacks submission

Copy the English text below into the corresponding DoraHacks fields. The project is a solo submission by the public GitHub user `ogeth777`.

## Project name

```text
Price Guard
```

## Short tagline

```text
Multi-oracle BTC/USD price protection on Stellar
```

## Hackathon

```text
Stellar Hacks: Full Orbit
```

## Public links

```text
Repository:
https://github.com/ogeth777/price-guard

Live dashboard:
https://price-guard-dashboard.vercel.app

Offline fixture demo (synthetic; not on-chain evidence):
https://price-guard-dashboard.vercel.app/offline.html

Integration guide:
https://github.com/ogeth777/price-guard/blob/main/INTEGRATION.md

Demo video (optional):
https://github.com/ogeth777/price-guard/blob/main/demo/price-guard-demo.mp4
```

## Team / author

```text
ogeth777
Solo project
```

## Short project description (copy-ready)

```text
Price Guard is a read-only Soroban MVP for Stellar Testnet that combines BTC/USD reports from Reflector, Chainlink and RedStone. It normalizes different decimal precisions, calculates a median, and checks price dispersion and quote age before returning a Safe, Stale, Dispersion or Invalid report.

LendingGuard demonstrates how another Soroban contract can consume the guarded median without accepting caller-supplied prices or moving funds. The included dashboard uses Stellar RPC simulation; its /api/config route verifies both deployed config() functions through read-only calls, and simulation responses are marked submitted: false. A separate /offline.html page provides disclosed deterministic fixtures for judges when RPC is unavailable; it is synthetic and is not on-chain evidence. Separate real Testnet invocation transactions are provided for verification.
```

## Full project description (copy-ready)

```text
DeFi protocols should not have to rely on a single unvalidated price feed. Price Guard is a small, composable safety primitive for lending and trading integrations. It reads BTC/USD reports directly from three public oracle contracts on Stellar Testnet: Reflector SEP-40, Chainlink Data Feeds and RedStone MultiFeed.

The contract normalizes the providers' different decimal formats to 8 decimal places, calculates the median, measures max/min dispersion in basis points, and checks the age of every quote. It returns an explicit Safe, Stale, Dispersion or Invalid report. Prices are never supplied by the caller, and the contract does not custody or move assets.

LendingGuard is an on-chain consumer example, not a complete lending protocol. Its safe_median() function calls the pinned Price Guard directly, while safe_median_with_oracles() accepts the pinned explicit oracle contracts. Both validate guard/oracle addresses, report structure, aggregation fields, ledger timestamp, freshness and pinned risk thresholds. They return the median only for a valid, fresh Safe report; unsafe reports return UnsafePrice, malformed Safe reports or non-pinned risk thresholds return InvalidReport, and substituted addresses return InvalidAddress. PriceGuard.config() and LendingGuard.config() expose the pinned Testnet configuration, and the explicit Price Guard entrypoint rejects substituted oracle addresses with InvalidOracle.

The included dashboard lets judges inspect the deployed configuration and contract reports through Stellar RPC simulation without a wallet, signature or real funds. Its /api/config route simulates both PriceGuard.config() and LendingGuard.config(), reports configVerification.status (verified, mismatch or unavailable), and marks simulation responses submitted: false. The repository also includes Rust tests, GitHub Actions CI, deployment and invocation evidence, RPC snapshots, and a captioned demo video. A separate /offline.html page provides five disclosed deterministic fixture scenarios, including a malformed Safe report, for network-independent review; it does not execute Soroban or substitute for on-chain evidence. The dashboard, offline page and demo generator do not submit on-chain transactions; the separate invocation transactions listed below are real Testnet submissions.

MVP scope: Stellar Testnet, BTC/USD, a 1% dispersion threshold and a 2-hour Testnet freshness threshold. Public Testnet oracle feeds can be delayed; a stale result is intentionally shown rather than hidden. This is a working MVP, not a production-ready DeFi protocol or a claim of real-world adoption.
```

## Why it matters

```text
A lending or trading protocol can make an unsafe decision if one oracle is stale or an outlier feed is accepted. Price Guard provides a reusable on-chain decision layer for pre-trade, pre-liquidation and valuation checks. The project combines multi-oracle aggregation, explicit report validation and pinned-address consumer integration in one verifiable Soroban workflow. INTEGRATION.md documents the target-user integration pattern and required handling of Safe, UnsafePrice, InvalidReport and InvalidAddress; it does not claim protocol adoption.
```

## Technical details

```text
Blockchain: Stellar Testnet
Smart contract language: Rust / Soroban
Soroban Rust SDK: 30.0.0
JavaScript SDK: 17.4.0
Node.js: 22.12 or newer

Price Guard functions: config(), guard_btc(), guard_btc_with_oracles(...)
LendingGuard functions: config(), safe_median(price_guard), safe_median_with_oracles(price_guard, reflector, chainlink, redstone)
Dashboard: live RPC simulation at the public dashboard; disclosed synthetic fixtures at /offline.html; config verification at /api/config (submitted: false).

Oracle providers:
- Reflector SEP-40 price feed
- Chainlink Data Feeds BTC/USD
- RedStone BTC/USD MultiFeed

Current pinned Price Guard contract ID:
CCI54PCZUTMUYYOOVWDUI4NR2EETRHYX44ESASJYNVQS7VKDQVCDNAAH

Current hardened LendingGuard contract ID:
CDMFIOZ6GZYF7KHLDDJAFMWFMFQ4LYS4B2VAELGMW6TTZE6EWKTRKBHK
```

## Real Testnet verification

The following separate transactions were checked on Stellar Expert and were Successful:

```text
Price Guard guard_btc() — ledger 6530625, returned Safe:
https://stellar.expert/explorer/testnet/tx/3c4bf652370e71d8097ed4f1f83c94ed9a08ff41fa5aa1e2ef9701c113347696

Price Guard guard_btc_with_oracles() — ledger 6530626, returned the same Safe median after pinned-oracle validation:
https://stellar.expert/explorer/testnet/tx/afbb28ae0e1dfb0dde373aa2bab95ac18ab6f380e3156b061b27c1817eea5596

LendingGuard safe_median() — ledger 6538370, returned the guarded median after pinned-address and report validation:
https://stellar.expert/explorer/testnet/tx/62990d62b7808ab7e4ceafc3129d20c1d7d0bf321869dcef68e001dd861e970e

LendingGuard safe_median_with_oracles() — ledger 6538372, returned the guarded median after pinned guard/oracle and report validation:
https://stellar.expert/explorer/testnet/tx/436de224d31dff01ddeca9fb798de07f7c3f53e4575cda98f10cb00b8f0a694d
```

Deployment evidence:

```text
Price Guard WASM upload:
https://stellar.expert/explorer/testnet/tx/8c961f17b6ef29825af6eb12b1aebab553151c7bdb39cea5595f236633025636

Price Guard contract creation — Successful, ledger 6530616:
https://stellar.expert/explorer/testnet/tx/7075d7cf0699e444b92478f5693d2c3e1b06b1779b03e70d122c37d9f4613209

LendingGuard WASM upload:
https://stellar.expert/explorer/testnet/tx/c6082b933b44a0f59e95d62db9eddad0702c00320d554913d265c18b948c25a1

LendingGuard contract creation — Successful, ledger 6538367:
https://stellar.expert/explorer/testnet/tx/781d5e2055e0722cde9954d2569ae6c478be2ba456177a2a5076ab108ae7daa5
```

The recorded Price Guard invocations returned median `5074748400000` at ledgers `6530625`–`6530626`; the hardened LendingGuard invocations returned median `5089089839205` at ledgers `6538370` and `6538372`. Machine-readable evidence is in `demo/onchain-current.json`.

## Judge criteria — concise evidence map

```text
Working product: Price Guard builds and runs on Stellar Testnet. The repository includes run instructions, a public dashboard, successful CI, read-only config verification for both deployed config() functions, a disclosed offline fixture demo with runtime checks, and separate real deployment/invocation transactions for both contracts. RPC and fixture results are explicitly distinguished from real transactions and from each other.

Innovation: The differentiator is the combination of multi-oracle aggregation with pinned-address validation and consumer-side verification of report structure, aggregation fields, ledger timestamp, freshness, and pinned risk thresholds. This is a focused composable safety primitive; no claim of unprecedented novelty is made.

Market fit: The target user is a Soroban lending or trading protocol developer that needs a composable pre-trade, pre-liquidation, or valuation safety check. LendingGuard and INTEGRATION.md demonstrate the integration pattern and required error handling; they are not a complete lending protocol, and no real-world adoption is claimed.

Code quality: The repository includes Rust tests, optimized Wasm builds, GitHub Actions CI, pinned-address regression tests, and tests for malformed/stale reports and inflated or deflated risk thresholds. No formal security audit or production-ready claim is made.
```

## How to run

```bash
npm install
npm start
```

Then open the local URL shown in the terminal (by default port `3000`). For the network-independent fixture walkthrough, open `/offline.html` on the same server; it is synthetic and not on-chain evidence. The public dashboard is available at https://price-guard-dashboard.vercel.app.

Dashboard, offline fixture and config-verification regression checks:

```bash
npm run check:dashboard
```

Contract tests and build:

```bash
cd contracts/price_guard
cargo test --workspace
stellar contract build
```

For contract development, use Rust stable with the `wasm32v1-none` target and Stellar CLI. GitHub Actions CI runs the Rust tests, Wasm builds and dashboard checks.

## Demo video note

A separate `/offline.html` page provides deterministic fixture scenarios for network-independent review; it is explicitly labeled as synthetic and is not on-chain evidence.

The optional 30-second captioned video includes historical RPC snapshots of Safe and Stale Testnet reports and a simulated LendingGuard.safe_median() result. It may show earlier deployment IDs; current IDs are listed under Technical details and in `demo/onchain-current.json`. It is not represented as a recording of a submitted transaction. If DoraHacks requests a video upload, upload `demo/price-guard-demo.mp4` from the repository.

## MVP limitations

```text
This is a Testnet MVP, not a production-ready DeFi protocol. The initial use case is BTC/USD. Thresholds are Testnet settings, not a production risk recommendation. LendingGuard pins Testnet guard and oracle addresses and rejects mismatches with InvalidAddress; other networks or protocol-specific configurations require a new reviewed deployment. The dashboard and demo use RPC simulation and do not submit on-chain transactions; the separate invocation transactions above are real submissions. Public Testnet feeds can be delayed, and stale results are shown explicitly. The offline page is synthetic fixture data and does not replace live RPC or on-chain evidence.
```
