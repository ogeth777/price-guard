# Price Guard — submission pitch

## One-liner

**Price Guard is a read-only Soroban contract that combines Reflector, Chainlink and RedStone BTC/USD prices into a median with freshness and dispersion protection.**

## DoraHacks description (copy-ready)

DeFi protocols should not have to trust a single price feed. Price Guard is a small Stellar safety primitive for lending and trading integrations.

The contract reads three public oracle contracts directly on Stellar Testnet:

- Reflector SEP-40 price feed
- Chainlink Data Feeds BTC/USD
- RedStone BTC/USD MultiFeed

It normalizes each provider's decimal precision to 8 places, calculates the median, measures max/min dispersion in basis points, and checks the age of every quote. The result is an explicit `Safe`, `Stale`, `Dispersion`, or `Invalid` report. Prices are never supplied by the caller, and the contract does not custody or move assets.

The included dashboard calls the deployed contract through Stellar RPC simulation, so judges can inspect the live report without a wallet or signature. `LendingGuard.safe_median()` provides an on-chain consumer example: it returns the median only for `Safe` and returns `UnsafePrice` for every unsafe report.

The repository includes Rust unit tests, provider interfaces, deployment transaction hashes, GitHub Actions CI, real RPC snapshots and a 30-second captioned demo video: `demo/price-guard-demo.mp4`.

**MVP scope:** Stellar Testnet, BTC/USD, 1% dispersion threshold and 2-hour Testnet freshness threshold. Public Testnet feeds can be delayed; a stale result is intentionally shown rather than hidden.

## Why it matters

A lending protocol can be technically correct and still make an unsafe decision if one oracle is stale or an outlier feed is accepted. Price Guard provides a reusable decision layer that another protocol can call before opening, liquidating, or valuing a position.

The initial target user is a Soroban lending or trading protocol developer that needs a composable pre-trade safety check. The included LendingGuard contract demonstrates the integration pattern; it is not a complete lending protocol.

The project focuses on a narrow, verifiable workflow:

1. Read live on-chain prices from three providers.
2. Normalize incompatible numeric formats.
3. Apply median, dispersion and freshness rules.
4. Return a transparent report for another contract or UI.

## Judge verification

- Price Guard contract: `CBVNBWDFNHOKF7SPWU6WAOEHR54UOEHCXOXS4UL7OUYG7WT5PKA6DGRY`
- Current LendingGuard consumer contract: `CBNSPSWU2HXBDMR4ZKN6BW7QFVB23FO6JIV6WWKIIRY7C7HC5UHV5NOH`
- Network: Stellar Testnet
- Real Price Guard invocation: [transaction `19edd18e…18cf`](https://stellar.expert/explorer/testnet/tx/19edd18edede0332dca5450b4918790e7077f8874de29951a8e398b1fb3418cf), Successful, returned `Safe`
- Initial LendingGuard invocation: [transaction `ad606389…93b`](https://stellar.expert/explorer/testnet/tx/ad6063894d06a6a1abbd130a0d57a6ba9052d9cff14363085d86ba661c70793b), Successful, returned median `4966904002341`
- Current LendingGuard `safe_median_with_oracles()` invocation: [transaction `a71a7e20…ec1b`](https://stellar.expert/explorer/testnet/tx/a71a7e20bddbf8dd01cdae48534e0f12a08624ce6edbc73ad86bf335aec6ec1b), Successful in ledger `6529800`, returned median `4975663628416`
- Functions: `guard_btc()`, `guard_btc_with_oracles(...)`, `safe_median(price_guard)`, and `safe_median_with_oracles(...)`
- Price Guard upload transaction: `0f576db97a886834dd3935dfe83386b3543c3f18dfb7d8d66759c7e2279d4816`
- Price Guard creation transaction: `70d64242a8681da3726860ad0508ada747b2e9e3f93e86176164c3cc65d4c6d0`
- Current LendingGuard upload transaction: `79c3dc785b4904734c158cb4bb024c9f6fb946c7c645a997a01ca7f313f33efc`
- Current LendingGuard creation transaction: `41b2bdafafa24e1dddaf93ddad13e28280f9c197bd7ae3da690a1b5810cb2d40`
- Demo video: `demo/price-guard-demo.mp4`
- Public dashboard: https://price-guard-dashboard.vercel.app
- Local dashboard: run `npm install && npm start` in the repository.
- Tests: `cd contracts/price_guard && cargo test --workspace`

## 60-second demo script

**0–10 seconds — problem**  
“DeFi protocols should not make financial decisions from one unvalidated price feed.”

**10–25 seconds — product**  
“Price Guard reads Reflector, Chainlink and RedStone directly on Stellar Testnet. The contract normalizes their different decimal formats and calculates a median.”

**25–40 seconds — safety**  
“It then checks dispersion and timestamp freshness. If a feed is stale or an outlier appears, the report says Stale or Dispersion instead of hiding the problem.”

**40–50 seconds — verification**  
“Open the dashboard and inspect the three quotes and the deployed Soroban contract ID. The dashboard uses RPC simulation; separate real Testnet invocation transactions for both contracts are listed in Judge verification.”

**50–60 seconds — scope**  
“This is a focused Testnet MVP with unit tests and a configurable aggregation entrypoint. The next step is a protocol-specific risk policy and mainnet configuration.”

## Honest risks

- Public Testnet oracle deployments can be delayed or unavailable.
- The dashboard and demo use RPC simulation; they do not submit on-chain transactions. Separate real invocation transactions for both contracts are listed under **Judge verification**. LendingGuard is deployed consumer code, but its dashboard demo result is simulated.
- LendingGuard supports both default and explicit-oracle entrypoints, but caller-supplied guard and oracle addresses must be pinned and validated before production use.
- The 2-hour freshness threshold is a Testnet MVP setting, not a production risk recommendation.
- The initial feed is BTC/USD; other assets require their own feed configuration.
- This is a safety primitive, not a complete DeFi protocol or a guarantee against oracle manipulation.
