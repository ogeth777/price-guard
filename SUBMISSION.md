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

The included dashboard calls the deployed contract through Stellar RPC simulation, so judges can inspect the live report without a wallet or signature. `LendingGuard.safe_median()` and `safe_median_with_oracles()` provide on-chain consumer examples: they validate the pinned guard/oracle addresses and return the median only for a valid, fresh `Safe` report, return `UnsafePrice` for unsafe reports, reject malformed Safe reports with `InvalidReport`, and reject substituted addresses with `InvalidAddress`. `LendingGuard.config()` exposes the Testnet pins.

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

- Current hardened Price Guard contract: `CCXTBREDHR2SRDXJ3JNDOTVASE4PQNPNSTSX6YDIJ6VBSZKC2BWPASBM`
- Current pinned LendingGuard consumer contract: `CASLNJEWLJVW73JBFWXC43H5WPWR5XGLFIVJXEKP5R5F6TMWMSHFDB44`
- Network: Stellar Testnet
- Real Price Guard invocation: [transaction `3786ce9b…b5cc`](https://stellar.expert/explorer/testnet/tx/3786ce9be8e01f1dd03aa551d8f64097317408db11b2212e7779da2bf531b5cc), Successful in ledger `6529986`, returned `Safe`
- Real pinned LendingGuard `safe_median()` invocation: [transaction `bd5e8caa…d31`](https://stellar.expert/explorer/testnet/tx/bd5e8caaf8112cd465ad96cc9a831dd8d0b938c8367403eb36000847937dbd31), Successful in ledger `6530475`, returned median `4984090423439`
- Real pinned LendingGuard `safe_median_with_oracles()` invocation: [transaction `f5670550…643`](https://stellar.expert/explorer/testnet/tx/f5670550ff94be4b79d9a815fce40a702d1e26368563db5738c6dfca6df65643), Successful in ledger `6530477`, returned median `4984090423439`
- Functions: `config()`, `guard_btc()`, `guard_btc_with_oracles(...)`, `safe_median(price_guard)`, and `safe_median_with_oracles(...)`
- Price Guard upload transaction: `838321b912f95a573996967742893d82535c4566b29e3bf896f2fdf667d4fb33`
- Price Guard creation transaction: `5445724d793f7b064e44f8b6ed49a0ca88504b994a537268dd22c04bcaffccab`
- LendingGuard upload transaction: `ad10aa1d803ec14c17e9d814d34598b95fd6982355e9c60fa5747dbef0af18d1`
- LendingGuard creation transaction: `9218730f486efa27c20a9c1eb116c6fa88070e12e603a304ed3155b115738f45`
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
- LendingGuard pins the Testnet guard and oracle addresses and rejects mismatches with `InvalidAddress`. Other networks or protocol-specific configurations require a new reviewed deployment.
- The 2-hour freshness threshold is a Testnet MVP setting, not a production risk recommendation.
- The initial feed is BTC/USD; other assets require their own feed configuration.
- This is a safety primitive, not a complete DeFi protocol or a guarantee against oracle manipulation.
