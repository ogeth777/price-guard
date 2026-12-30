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

LendingGuard is an on-chain consumer example. Its safe_median() function calls Price Guard directly, and safe_median_with_oracles() accepts explicit oracle contracts. Both return the median only when the report is Safe. Stale, Dispersion and Invalid reports return UnsafePrice, giving a lending or trading protocol a simple blocking primitive.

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

Price Guard contract ID:
CBVNBWDFNHOKF7SPWU6WAOEHR54UOEHCXOXS4UL7OUYG7WT5PKA6DGRY

Current LendingGuard contract ID:
CBNSPSWU2HXBDMR4ZKN6BW7QFVB23FO6JIV6WWKIIRY7C7HC5UHV5NOH
```

## Verification transactions

```text
Price Guard WASM upload transaction:
0f576db97a886834dd3935dfe83386b3543c3f18dfb7d8d66759c7e2279d4816

Price Guard contract creation transaction:
70d64242a8681da3726860ad0508ada747b2e9e3f93e86176164c3cc65d4c6d0

Current LendingGuard WASM upload transaction:
79c3dc785b4904734c158cb4bb024c9f6fb946c7c645a997a01ca7f313f33efc

Current LendingGuard contract creation transaction:
41b2bdafafa24e1dddaf93ddad13e28280f9c197bd7ae3da690a1b5810cb2d40
```

The Price Guard and current LendingGuard creation transactions were checked on Stellar Expert and are Successful: Price Guard ledger `6513289`, current LendingGuard ledger `6529797`.

Real invocation transactions, also checked on Stellar Expert:

```text
Price Guard guard_btc() invocation — Successful, ledger 6529351, returned Safe:
19edd18edede0332dca5450b4918790e7077f8874de29951a8e398b1fb3418cf

Initial LendingGuard safe_median() invocation — Successful, ledger 6529357, returned median 4966904002341:
ad6063894d06a6a1abbd130a0d57a6ba9052d9cff14363085d86ba661c70793b

Current LendingGuard safe_median_with_oracles() invocation — Successful, ledger 6529800, returned median 4975663628416:
a71a7e20bddbf8dd01cdae48534e0f12a08624ce6edbc73ad86bf335aec6ec1b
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
This is a Testnet MVP, not a production-ready DeFi protocol. The initial use case is BTC/USD. Other assets require their own feed configuration. LendingGuard supports both default and explicit-oracle entrypoints, but caller-supplied guard and oracle addresses must be pinned and validated before production use. The dashboard and demo use RPC simulation and do not submit on-chain transactions; the separate invocation transactions above are real submissions. Thresholds are visible in the contract report and should be reviewed for each specific market. Public Testnet feeds can be delayed; the demo shows both Safe and Stale snapshots honestly.
```
