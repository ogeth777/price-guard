# Price Guard — DoraHacks submission

Copy the English text below into the corresponding DoraHacks fields for the existing Price Guard project. The public GitHub username is `ogeth777`; official DoraHacks submission association, eligibility and ownership must be confirmed in the user's DoraHacks account.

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

Evidence dashboard:
https://price-guard-dashboard.vercel.app

Integration guide:
https://github.com/ogeth777/price-guard/blob/main/INTEGRATION.md
```

## Public repository owner

```text
ogeth777
```

Please confirm the team/author field in DoraHacks; official submission association is not independently verified here.

## Short project description (copy-ready)

```text
Price Guard is a read-only Soroban MVP for Stellar Testnet that combines BTC/USD reports from Reflector, Chainlink and RedStone. It normalizes different decimal precisions, calculates a median, and checks price dispersion and quote age before returning a Safe, Stale, Dispersion or Invalid report.

LendingGuard demonstrates how another Soroban contract can consume the guarded median without accepting caller-supplied prices or moving funds. The repository includes real Testnet deployment and invocation transactions, Rust tests, CI and a static evidence dashboard with direct Stellar Expert links.
```

## Full project description (copy-ready)

```text
DeFi protocols should not have to rely on a single unvalidated price feed. Price Guard is a small, composable safety primitive for lending and trading integrations. It reads BTC/USD reports directly from three public oracle contracts on Stellar Testnet: Reflector SEP-40, Chainlink Data Feeds and RedStone MultiFeed.

The contract normalizes the providers' different decimal formats to 8 decimal places, calculates the median, measures max/min dispersion in basis points, and checks the age of every quote. It returns an explicit Safe, Stale, Dispersion or Invalid report. Prices are never supplied by the caller, and the contract does not custody or move assets.

LendingGuard is an on-chain consumer example, not a complete lending protocol. Its safe_median() function calls the pinned Price Guard directly, while safe_median_with_oracles() accepts the pinned explicit oracle contracts. Both validate guard/oracle addresses, report structure, aggregation fields, ledger timestamp, freshness and pinned risk thresholds. They return the median only for a valid, fresh Safe report; unsafe reports return UnsafePrice, malformed Safe reports or non-pinned thresholds return InvalidReport, and substituted addresses return InvalidAddress. PriceGuard.config() and LendingGuard.config() expose the pinned Testnet configuration, and the explicit Price Guard entrypoint rejects substituted oracle addresses with InvalidOracle.

The repository includes Rust tests, GitHub Actions CI, real deployment and invocation evidence, and a static evidence dashboard with direct Stellar Expert transaction links. INTEGRATION.md documents the target-user integration pattern and required error handling. The project is a Testnet MVP, not a production-ready DeFi protocol or a claim of real-world adoption.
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
Node.js: 22.12 or newer (static evidence dashboard)

Price Guard functions: config(), guard_btc(), guard_btc_with_oracles(...)
LendingGuard functions: config(), safe_median(price_guard), safe_median_with_oracles(price_guard, reflector, chainlink, redstone)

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
Price Guard guard_btc() — ledger 6530625:
https://stellar.expert/explorer/testnet/tx/3c4bf652370e71d8097ed4f1f83c94ed9a08ff41fa5aa1e2ef9701c113347696

Price Guard guard_btc_with_oracles() — ledger 6530626:
https://stellar.expert/explorer/testnet/tx/afbb28ae0e1dfb0dde373aa2bab95ac18ab6f380e3156b061b27c1817eea5596

LendingGuard safe_median() — ledger 6538370:
https://stellar.expert/explorer/testnet/tx/62990d62b7808ab7e4ceafc3129d20c1d7d0bf321869dcef68e001dd861e970e

LendingGuard safe_median_with_oracles() — ledger 6538372:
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

Machine-readable deployment and invocation evidence is in `demo/onchain-current.json`.

## Judge criteria — concise evidence map

```text
Working product: Price Guard builds and runs on Stellar Testnet. The repository includes run instructions, a static evidence dashboard, a GitHub Actions CI workflow, and separate real deployment/invocation transactions for both contracts. The dashboard presents contract IDs and direct Stellar Expert links. CI and production publication for the latest revision must be checked after publishing; no official score or placement is claimed.

Innovation: The differentiator is the combination of multi-oracle aggregation with pinned-address validation and consumer-side verification of report structure, aggregation fields, ledger timestamp, freshness, and pinned risk thresholds. This is a focused composable safety primitive; no claim of unprecedented novelty is made.

Market fit: The target user is a Soroban lending or trading protocol developer that needs a composable pre-trade, pre-liquidation, or valuation safety check. LendingGuard and INTEGRATION.md demonstrate the integration pattern and required error handling; they are not a complete lending protocol, and no real-world adoption is claimed.

Code quality: The repository includes Rust tests, optimized Wasm builds, GitHub Actions CI, pinned-address regression tests, and tests for malformed/stale reports and inflated or deflated risk thresholds. No formal security audit or production-ready claim is made.
```

## How to run

```bash
npm install
npm start
```

Then open the local URL shown in the terminal (by default port `3000`). The public evidence dashboard is available at https://price-guard-dashboard.vercel.app. No wallet, API key or environment secret is required for the static dashboard.

Static dashboard checks:

```bash
npm run check:dashboard
```

Contract tests and build:

```bash
cd contracts/price_guard
cargo test --workspace
stellar contract build
```

For contract development, use Rust stable with the `wasm32v1-none` target and Stellar CLI. GitHub Actions runs the Rust tests, Wasm builds and static dashboard checks.

## MVP limitations

```text
This is a Testnet MVP, not a production-ready DeFi protocol. The initial use case is BTC/USD. Thresholds are Testnet settings, not a production risk recommendation. LendingGuard pins Testnet guard and oracle addresses and rejects mismatches with InvalidAddress; other networks or protocol-specific configurations require a new reviewed deployment. Public Testnet feeds can be delayed, and stale results are reported explicitly. No mainnet deployment, formal security audit or real-world adoption is claimed.
```
