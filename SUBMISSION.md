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

- Current pinned Price Guard contract: `CCI54PCZUTMUYYOOVWDUI4NR2EETRHYX44ESASJYNVQS7VKDQVCDNAAH`
- Current pinned LendingGuard consumer contract: `CC32M3MH2SHDLHXKJGPU24TSWS4D4VOXN5R6ULTB4R6NNRGFVT43PGTH`
- Network: Stellar Testnet
- Real Price Guard `guard_btc()` invocation: [transaction `3c4bf652…696`](https://stellar.expert/explorer/testnet/tx/3c4bf652370e71d8097ed4f1f83c94ed9a08ff41fa5aa1e2ef9701c113347696), Successful in ledger `6530625`, returned `Safe` with median `5074748400000`
- Real Price Guard `guard_btc_with_oracles()` invocation: [transaction `afbb28ae…596`](https://stellar.expert/explorer/testnet/tx/afbb28ae0e1dfb0dde373aa2bab95ac18ab6f380e3156b061b27c1817eea5596), Successful in ledger `6530626`, returned the same `Safe` median after pinned-oracle validation
- Real pinned LendingGuard `safe_median()` invocation: [transaction `3f0a1dc6…03f`](https://stellar.expert/explorer/testnet/tx/3f0a1dc68bb7b3348fd3f83b59da9e7f4caff56662b481ca7f7abaee911bb03f), Successful in ledger `6530627`, returned median `5074748400000`
- Real pinned LendingGuard `safe_median_with_oracles()` invocation: [transaction `bfeb981a…086`](https://stellar.expert/explorer/testnet/tx/bfeb981a5cd11978a9c31bff176970f0f3a4d19aa5333cfb4dbd85709f239086), Successful in ledger `6530628`, returned median `5074748400000`
- Functions: `PriceGuard.config()`, `LendingGuard.config()`, `guard_btc()`, `guard_btc_with_oracles(...)`, `safe_median(price_guard)`, and `safe_median_with_oracles(...)`
- Price Guard upload transaction: `8c961f17b6ef29825af6eb12b1aebab553151c7bdb39cea5595f236633025636`
- Price Guard creation transaction: `7075d7cf0699e444b92478f5693d2c3e1b06b1779b03e70d122c37d9f4613209`
- LendingGuard upload transaction: `6c49b390a9de414eb5680e24fa71ba3400589ebddf9741b05dd7295932952bdd`
- LendingGuard creation transaction: `fc0c760829e75a3c8672cb173a5f55e431bdbebd49502bdf306445a353ea61c3`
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
“This is a focused Testnet MVP with unit tests and an explicit pinned-oracle entrypoint. The next step is a protocol-specific risk policy and a separately reviewed mainnet configuration.”

## Honest risks

- Public Testnet oracle deployments can be delayed or unavailable.
- The dashboard and demo use RPC simulation; they do not submit on-chain transactions. Separate real invocation transactions for both contracts are listed under **Judge verification**. LendingGuard is deployed consumer code, but its dashboard demo result is simulated.
- LendingGuard pins the Testnet guard and oracle addresses and rejects mismatches with `InvalidAddress`. Other networks or protocol-specific configurations require a new reviewed deployment.
- The 2-hour freshness threshold is a Testnet MVP setting, not a production risk recommendation.
- The initial feed is BTC/USD; other assets require their own feed configuration.
- This is a safety primitive, not a complete DeFi protocol or a guarantee against oracle manipulation.
