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

LendingGuard demonstrates how another Soroban contract can consume the guarded median without accepting caller-supplied prices or moving funds. The public dashboard uses Stellar RPC simulation; separate real Testnet invocation transactions are provided for verification.
```

## Full project description (copy-ready)

```text
DeFi protocols should not have to rely on a single unvalidated price feed. Price Guard is a small, composable safety primitive for lending and trading integrations. It reads BTC/USD reports directly from three public oracle contracts on Stellar Testnet: Reflector SEP-40, Chainlink Data Feeds and RedStone MultiFeed.

The contract normalizes the providers' different decimal formats to 8 decimal places, calculates the median, measures max/min dispersion in basis points, and checks the age of every quote. It returns an explicit Safe, Stale, Dispersion or Invalid report. Prices are never supplied by the caller, and the contract does not custody or move assets.

LendingGuard is an on-chain consumer example, not a complete lending protocol. Its safe_median() function calls the pinned Price Guard directly, while safe_median_with_oracles() accepts the pinned explicit oracle contracts. Both validate guard/oracle addresses, report structure, aggregation fields, ledger timestamp and freshness. They return the median only for a valid, fresh Safe report; unsafe reports return UnsafePrice, malformed Safe reports return InvalidReport, and substituted addresses return InvalidAddress. PriceGuard.config() and LendingGuard.config() expose the pinned Testnet configuration, and the explicit Price Guard entrypoint rejects substituted oracle addresses with InvalidOracle.

The included dashboard lets judges inspect the deployed configuration and contract reports through Stellar RPC simulation without a wallet, signature or real funds. The repository also includes Rust tests, GitHub Actions CI, deployment and invocation evidence, RPC snapshots, and a captioned demo video. The dashboard and demo generator do not submit on-chain transactions; the separate invocation transactions listed below are real Testnet submissions.

MVP scope: Stellar Testnet, BTC/USD, a 1% dispersion threshold and a 2-hour Testnet freshness threshold. Public Testnet oracle feeds can be delayed; a stale result is intentionally shown rather than hidden. This is a working MVP, not a production-ready DeFi protocol or a claim of real-world adoption.
```

## Why it matters

```text
A lending or trading protocol can make an unsafe decision if one oracle is stale or an outlier feed is accepted. Price Guard provides a reusable on-chain decision layer for pre-trade, pre-liquidation and valuation checks. The project combines multi-oracle aggregation, explicit report validation and pinned-address consumer integration in one verifiable Soroban workflow.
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

Oracle providers:
- Reflector SEP-40 price feed
- Chainlink Data Feeds BTC/USD
- RedStone BTC/USD MultiFeed

Current pinned Price Guard contract ID:
CCI54PCZUTMUYYOOVWDUI4NR2EETRHYX44ESASJYNVQS7VKDQVCDNAAH

Current pinned LendingGuard contract ID:
CC32M3MH2SHDLHXKJGPU24TSWS4D4VOXN5R6ULTB4R6NNRGFVT43PGTH
```

## Real Testnet verification

The following separate transactions were checked on Stellar Expert and were Successful:

```text
Price Guard guard_btc() — ledger 6530625, returned Safe:
https://stellar.expert/explorer/testnet/tx/3c4bf652370e71d8097ed4f1f83c94ed9a08ff41fa5aa1e2ef9701c113347696

Price Guard guard_btc_with_oracles() — ledger 6530626, returned the same Safe median after pinned-oracle validation:
https://stellar.expert/explorer/testnet/tx/afbb28ae0e1dfb0dde373aa2bab95ac18ab6f380e3156b061b27c1817eea5596

LendingGuard safe_median() — ledger 6530627, returned the guarded median after pinned-address and report validation:
https://stellar.expert/explorer/testnet/tx/3f0a1dc68bb7b3348fd3f83b59da9e7f4caff56662b481ca7f7abaee911bb03f

LendingGuard safe_median_with_oracles() — ledger 6530628, returned the guarded median after pinned guard/oracle and report validation:
https://stellar.expert/explorer/testnet/tx/bfeb981a5cd11978a9c31bff176970f0f3a4d19aa5333cfb4dbd85709f239086
```

Deployment evidence:

```text
Price Guard WASM upload:
https://stellar.expert/explorer/testnet/tx/8c961f17b6ef29825af6eb12b1aebab553151c7bdb39cea5595f236633025636

Price Guard contract creation — Successful, ledger 6530616:
https://stellar.expert/explorer/testnet/tx/7075d7cf0699e444b92478f5693d2c3e1b06b1779b03e70d122c37d9f4613209

LendingGuard WASM upload:
https://stellar.expert/explorer/testnet/tx/6c49b390a9de414eb5680e24fa71ba3400589ebddf9741b05dd7295932952bdd

LendingGuard contract creation — Successful, ledger 6530621:
https://stellar.expert/explorer/testnet/tx/fc0c760829e75a3c8672cb173a5f55e431bdbebd49502bdf306445a353ea61c3
```

The recorded invocations returned median `5074748400000` at those ledgers. Machine-readable evidence is in `demo/onchain-current.json`.

## How to run

```bash
npm install
npm start
```

Then open the local URL shown in the terminal (by default port `3000`). The public dashboard is available at https://price-guard-dashboard.vercel.app.

Contract tests and build:

```bash
cd contracts/price_guard
cargo test --workspace
stellar contract build
```

For contract development, use Rust stable with the `wasm32v1-none` target and Stellar CLI. GitHub Actions CI runs the Rust tests, Wasm builds and dashboard checks.

## Demo video note

The optional 30-second captioned video includes historical RPC snapshots of Safe and Stale Testnet reports and a simulated LendingGuard.safe_median() result. It is not represented as a recording of a submitted transaction. If DoraHacks requests a video upload, upload `demo/price-guard-demo.mp4` from the repository.

## MVP limitations

```text
This is a Testnet MVP, not a production-ready DeFi protocol. The initial use case is BTC/USD. Thresholds are Testnet settings, not a production risk recommendation. LendingGuard pins Testnet guard and oracle addresses and rejects mismatches with InvalidAddress; other networks or protocol-specific configurations require a new reviewed deployment. The dashboard and demo use RPC simulation and do not submit on-chain transactions; the separate invocation transactions above are real submissions. Public Testnet feeds can be delayed, and stale results are shown explicitly.
```
