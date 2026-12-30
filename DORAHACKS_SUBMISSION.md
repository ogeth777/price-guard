# Price Guard — DoraHacks submission (English)

Copy the sections below into the corresponding DoraHacks fields. Replace only the bracketed placeholders with your own information.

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

## Public repository URL

```text
[PASTE_YOUR_PUBLIC_GITHUB_REPOSITORY_URL]
```

## Live demo URL (optional)

```text
[PASTE_YOUR_LIVE_DEMO_URL]
```

If no public demo URL is available, write:

```text
No public demo URL. The repository includes instructions to run the local dashboard with npm install && npm start.
```

## Team / author

```text
[YOUR_NAME_OR_TEAM_NAME]
Solo project
```

## Full project description

```text
Price Guard is a read-only Soroban contract that combines BTC/USD prices from Reflector, Chainlink and RedStone into a guarded median price on Stellar Testnet.

DeFi protocols should not have to trust a single price feed. Price Guard provides a reusable safety primitive for lending and trading integrations. The contract reads three public oracle contracts directly, normalizes their different decimal precisions, calculates the median, measures price dispersion in basis points, and checks the age of every quote.

The contract returns an explicit Safe, Stale, Dispersion or Invalid report. Prices are never supplied by the caller, and the contract does not custody or move funds.

The included dashboard calls the deployed contract through Stellar RPC simulation. Judges can inspect the live report without a wallet, signature or real funds.

MVP scope: Stellar Testnet, BTC/USD, a 1% dispersion threshold and a 2-hour Testnet freshness threshold. Public Testnet oracle feeds can be delayed; a stale result is intentionally displayed rather than hidden.
```

## Technical details

```text
Blockchain: Stellar Testnet
Smart contract language: Rust / Soroban
Soroban Rust SDK: 30.0.0
JavaScript SDK: 17.4.0
Node.js: 22.12 or newer
Contract function: guard_btc()
Additional entrypoint: guard_btc_with_oracles(...)

Oracle providers:
- Reflector SEP-40 price feed
- Chainlink Data Feeds BTC/USD
- RedStone BTC/USD MultiFeed

Price Guard contract ID:
CBVNBWDFNHOKF7SPWU6WAOEHR54UOEHCXOXS4UL7OUYG7WT5PKA6DGRY
```

## Verification transactions

```text
WASM upload transaction:
0f576db97a886834dd3935dfe83386b3543c3f18dfb7d8d66759c7e2279d4816

Contract creation transaction:
70d64242a8681da3726860ad0508ada747b2e9e3f93e86176164c3cc65d4c6d0
```

## How to run

```text
npm install
npm start
```

Contract tests and build:

```bash
cd contracts/price_guard
cargo test
stellar contract build
```

## MVP limitations

```text
This is a Testnet MVP, not a production-ready DeFi protocol. The initial use case is BTC/USD. Other assets require their own feed configuration. Thresholds are visible in the contract report and should be reviewed for each specific market.
```
