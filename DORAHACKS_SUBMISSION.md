# Price Guard — DoraHacks submission (English)

Copy the sections below into the corresponding DoraHacks fields. The author uses the public GitHub handle `ogeth777`; the project is solo.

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
https://github.com/ogeth777/price-guard
```

## Demo video URL

```text
https://github.com/ogeth777/price-guard/blob/main/demo/price-guard-demo.mp4
```

The 30-second captioned video includes RPC snapshots of `Safe` and `Stale` Testnet reports and a simulated `LendingGuard.safe_median()` result. The dashboard and demo generator do not submit on-chain transactions. If DoraHacks requests a video upload, upload `demo/price-guard-demo.mp4` from the repository.

## Live demo URL (optional)

```text
https://price-guard-dashboard.vercel.app
```

The public Vercel dashboard exposes live `guard_btc()` and `safe_median()` simulations through `/api/guard` and `/api/lending-guard`. Local instructions: `npm install && npm start`.

## Team / author

```text
ogeth777
Solo project
```

## Full project description

```text
Price Guard is a read-only Soroban contract that combines BTC/USD prices from Reflector, Chainlink and RedStone into a guarded median price on Stellar Testnet.

DeFi protocols should not have to trust a single price feed. Price Guard reads three public oracle contracts directly, normalizes their different decimal precisions, calculates the median, measures price dispersion in basis points, and checks the age of every quote.

The initial target user is a Soroban lending or trading protocol developer that needs a composable pre-trade safety check. Because the guard and consumer are Soroban contracts, another contract can call the safety check directly without submitting prices off-chain.

The contract returns an explicit Safe, Stale, Dispersion or Invalid report. Prices are never supplied by the caller, and the contract does not custody or move funds.

LendingGuard is an on-chain consumer example. Its safe_median() function calls Price Guard directly, and safe_median_with_oracles() accepts explicit oracle contracts. Both validate report structure, aggregation fields, ledger timestamp and freshness. They return the median only for a valid, fresh Safe report; Stale, Dispersion and Invalid reports return UnsafePrice, and malformed Safe reports return InvalidReport.

The included dashboard calls the deployed contract through Stellar RPC simulation. Judges can inspect the live report at https://price-guard-dashboard.vercel.app without a wallet, signature or real funds. The repository also includes a captioned demo video, RPC snapshots, real invocation transactions for both contracts, and GitHub Actions CI.

MVP scope: Stellar Testnet, BTC/USD, a 1% dispersion threshold and a 2-hour Testnet freshness threshold. Public Testnet oracle feeds can be delayed; a stale result is intentionally displayed rather than hidden.
```

## Technical details

```text
Blockchain: Stellar Testnet
Smart contract language: Rust / Soroban
Soroban Rust SDK: 30.0.0
JavaScript SDK: 17.4.0
Node.js: 22.12 or newer

Price Guard function: guard_btc()
Additional entrypoint: guard_btc_with_oracles(...)
LendingGuard functions: safe_median(price_guard) and safe_median_with_oracles(price_guard, reflector, chainlink, redstone)

Oracle providers:
- Reflector SEP-40 price feed
- Chainlink Data Feeds BTC/USD
- RedStone BTC/USD MultiFeed

Current hardened Price Guard contract ID:
CCXTBREDHR2SRDXJ3JNDOTVASE4PQNPNSTSX6YDIJ6VBSZKC2BWPASBM

Current hardened LendingGuard contract ID:
CCVFM4YSIHVBH5ZXE4CZSTPF6HACGF2LLRIAREX6HUYS2ZSB2J23JAV2
```

## Verification transactions

```text
Price Guard WASM upload transaction:
838321b912f95a573996967742893d82535c4566b29e3bf896f2fdf667d4fb33

Price Guard contract creation transaction:
5445724d793f7b064e44f8b6ed49a0ca88504b994a537268dd22c04bcaffccab

Current LendingGuard WASM upload transaction:
60e08f66af33dd6a37054a44428b39faf17b7d5f1594f3669d78f8afd0c10b03

Current LendingGuard contract creation transaction:
8e4fed9a891d5767ca23093d34512071028210da4d412da154653d32b329517b
```

The current Price Guard and LendingGuard creation transactions were checked on Stellar Expert and are Successful: Price Guard ledger `6529984`, current LendingGuard ledger `6529988`.

Real invocation transactions, also checked on Stellar Expert:

```text
Current hardened Price Guard guard_btc() invocation — Successful, ledger 6529986, returned Safe with feed-reported Chainlink decimals:
3786ce9be8e01f1dd03aa551d8f64097317408db11b2212e7779da2bf531b5cc

Current hardened LendingGuard safe_median() invocation — Successful, ledger 6530090, returned median 4984090423439 after report validation through the default Price Guard entrypoint:
fb4a2450342211af205bae34e26d78da62da2037db718c776682dcad0f39a301

Current hardened LendingGuard safe_median_with_oracles() invocation — Successful, ledger 6529990, returned median 4975239054308 after report validation through the explicit-oracle entrypoint:
267e5167acd0fc75a022fa2f0a4dbda7acc13cb6a670b7acae1b81f08c5bd4ee
```

The dashboard itself uses RPC simulation and does not submit transactions; the invocation transactions above are separate real Testnet transactions.

## How to run

```text
npm install
npm start
```

Contract tests and build:

```bash
cd contracts/price_guard
cargo test --workspace
stellar contract build
```

CI runs Rust tests, Wasm builds and dashboard syntax checks through GitHub Actions:
https://github.com/ogeth777/price-guard/actions/workflows/ci.yml

## MVP limitations

```text
This is a Testnet MVP, not a production-ready DeFi protocol. The initial use case is BTC/USD. Other assets require their own feed configuration. LendingGuard validates report structure and freshness, but caller-supplied guard and oracle addresses must still be pinned and validated before production use. The dashboard and demo use RPC simulation and do not submit on-chain transactions; the separate invocation transactions above are real submissions. Thresholds are visible in the contract report and should be reviewed for each specific market. Public Testnet feeds can be delayed; the demo shows both Safe and Stale snapshots honestly.
```
