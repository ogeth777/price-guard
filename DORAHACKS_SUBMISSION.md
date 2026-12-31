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

The public Vercel dashboard exposes live `guard_btc()`, `safe_median()` and `safe_median_with_oracles()` simulations through `/api/guard`, `/api/lending-guard` and `/api/lending-guard?mode=oracles`. `PriceGuard.config()` and `LendingGuard.config()` expose the pinned Testnet configuration; `/api/config` exposes the same public deployment data. Local instructions: `npm install && npm start`.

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

LendingGuard is an on-chain consumer example. Its safe_median() function calls the pinned Price Guard directly, and safe_median_with_oracles() accepts the pinned explicit oracle contracts. Both validate guard/oracle addresses, report structure, aggregation fields, ledger timestamp and freshness. They return the median only for a valid, fresh Safe report; Stale, Dispersion and Invalid reports return UnsafePrice, malformed Safe reports return InvalidReport, and substituted addresses return InvalidAddress. PriceGuard.config() exposes the pinned oracle and risk settings, and guard_btc_with_oracles() rejects substituted oracle addresses with InvalidOracle.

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

Price Guard functions: config(), guard_btc(), and guard_btc_with_oracles(...)
LendingGuard functions: config(), safe_median(price_guard), and safe_median_with_oracles(price_guard, reflector, chainlink, redstone)

Oracle providers:
- Reflector SEP-40 price feed
- Chainlink Data Feeds BTC/USD
- RedStone BTC/USD MultiFeed

Current pinned Price Guard contract ID:
CCI54PCZUTMUYYOOVWDUI4NR2EETRHYX44ESASJYNVQS7VKDQVCDNAAH

Current pinned LendingGuard contract ID:
CC32M3MH2SHDLHXKJGPU24TSWS4D4VOXN5R6ULTB4R6NNRGFVT43PGTH
```

## Verification transactions

```text
Price Guard WASM upload transaction:
8c961f17b6ef29825af6eb12b1aebab553151c7bdb39cea5595f236633025636

Price Guard contract creation transaction:
7075d7cf0699e444b92478f5693d2c3e1b06b1779b03e70d122c37d9f4613209

Current pinned LendingGuard WASM upload transaction:
6c49b390a9de414eb5680e24fa71ba3400589ebddf9741b05dd7295932952bdd

Current pinned LendingGuard contract creation transaction:
fc0c760829e75a3c8672cb173a5f55e431bdbebd49502bdf306445a353ea61c3
```

The current Price Guard and LendingGuard creation transactions were checked on Stellar Expert and are Successful: Price Guard ledger `6530616`, current pinned LendingGuard ledger `6530621`.

Real invocation transactions, also checked on Stellar Expert:

```text
Current pinned Price Guard guard_btc() invocation — Successful, ledger 6530625, returned Safe with median 5074748400000 and feed-reported Chainlink decimals:
3c4bf652370e71d8097ed4f1f83c94ed9a08ff41fa5aa1e2ef9701c113347696

Current pinned Price Guard guard_btc_with_oracles() invocation — Successful, ledger 6530626, returned the same Safe median after pinned-oracle validation:
afbb28ae0e1dfb0dde373aa2bab95ac18ab6f380e3156b061b27c1817eea5596

Current pinned LendingGuard safe_median() invocation — Successful, ledger 6530627, returned median 5074748400000 after pinned-address and report validation through the default Price Guard entrypoint:
3f0a1dc68bb7b3348fd3f83b59da9e7f4caff56662b481ca7f7abaee911bb03f

Current pinned LendingGuard safe_median_with_oracles() invocation — Successful, ledger 6530628, returned median 5074748400000 after pinned guard/oracle and report validation through the explicit-oracle entrypoint:
bfeb981a5cd11978a9c31bff176970f0f3a4d19aa5333cfb4dbd85709f239086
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
This is a Testnet MVP, not a production-ready DeFi protocol. The initial use case is BTC/USD. Other assets require their own feed configuration. LendingGuard pins the Testnet guard and oracle addresses and rejects mismatches with InvalidAddress; other networks or protocol-specific configurations require a new reviewed deployment. The dashboard and demo use RPC simulation and do not submit on-chain transactions; the separate invocation transactions above are real submissions. Thresholds are visible in the contract report and should be reviewed for each specific market. Public Testnet feeds can be delayed; the demo shows both Safe and Stale snapshots honestly.
```
