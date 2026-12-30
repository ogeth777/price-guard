# Price Guard

**Multi-oracle BTC/USD price protection for Stellar.**  
Built for [Stellar Hacks: Full Orbit](https://dorahacks.io/hackathon/stellar-hacks-full-orbit/detail).

![CI](https://github.com/ogeth777/price-guard/actions/workflows/ci.yml/badge.svg)

Price Guard is a read-only Soroban contract that reads three live oracle contracts directly, normalizes their different numeric precisions, and returns a guarded BTC/USD price. It does not accept prices from a user and does not move funds.

## Why this project

DeFi protocols need more than a single price feed. Price Guard provides a small, composable safety primitive for lending and trading integrations:

- **Median consensus** across Reflector, Chainlink and RedStone.
- **Freshness checks** so stale data is not silently used.
- **Dispersion checks** so an outlier cannot pass unnoticed.
- **Precision normalization** for providers that use different decimal formats.
- **Configurable aggregation entrypoint** for supplying other oracle addresses.

The project is deliberately scoped as a working MVP rather than an unfinished moonshot.

## Live Testnet deployment

- **Price Guard contract:** `CBVNBWDFNHOKF7SPWU6WAOEHR54UOEHCXOXS4UL7OUYG7WT5PKA6DGRY`
- **Network:** Stellar Testnet
- **Read function:** `guard_btc()`
- **Upload transaction:** [`0f576db97a886834dd3935dfe83386b3543c3f18dfb7d8d66759c7e2279d4816`](https://stellar.expert/explorer/testnet/tx/0f576db97a886834dd3935dfe83386b3543c3f18dfb7d8d66759c7e2279d4816)
- **Contract creation transaction:** [`70d64242a8681da3726860ad0508ada747b2e9e3f93e86176164c3cc65d4c6d0`](https://stellar.expert/explorer/testnet/tx/70d64242a8681da3726860ad0508ada747b2e9e3f93e86176164c3cc65d4c6d0)
- **Contract explorer:** [View on Stellar Expert](https://stellar.expert/explorer/testnet/contract/CBVNBWDFNHOKF7SPWU6WAOEHR54UOEHCXOXS4UL7OUYG7WT5PKA6DGRY)
- **Current LendingGuard consumer contract:** `CBNSPSWU2HXBDMR4ZKN6BW7QFVB23FO6JIV6WWKIIRY7C7HC5UHV5NOH`
- **Consumer functions:** `safe_median(price_guard)` and `safe_median_with_oracles(price_guard, reflector, chainlink, redstone)` — return the median only for `Safe`, otherwise `UnsafePrice`.
- **Current consumer upload transaction:** [`79c3dc785b4904734c158cb4bb024c9f6fb946c7c645a997a01ca7f313f33efc`](https://stellar.expert/explorer/testnet/tx/79c3dc785b4904734c158cb4bb024c9f6fb946c7c645a997a01ca7f313f33efc)
- **Current consumer creation transaction:** [`41b2bdafafa24e1dddaf93ddad13e28280f9c197bd7ae3da690a1b5810cb2d40`](https://stellar.expert/explorer/testnet/tx/41b2bdafafa24e1dddaf93ddad13e28280f9c197bd7ae3da690a1b5810cb2d40)
- **Current consumer explorer:** [View on Stellar Expert](https://stellar.expert/explorer/testnet/contract/CBNSPSWU2HXBDMR4ZKN6BW7QFVB23FO6JIV6WWKIIRY7C7HC5UHV5NOH)
- **Initial consumer deployment:** `CDYJMI7MNWRJ4Z57ATKLH6VZCH3MQT4YIIJWSCM623LHIZCVPPUH46OS`; its earlier invocation evidence is retained below.

The Price Guard and current consumer creation transactions were checked on Stellar Expert and are **Successful**: Price Guard in ledger `6513289` and current LendingGuard in ledger `6529797`.

### Real invocation evidence

- [Price Guard `guard_btc()` invocation](https://stellar.expert/explorer/testnet/tx/19edd18edede0332dca5450b4918790e7077f8874de29951a8e398b1fb3418cf): **Successful**, ledger `6529351`, returned `Safe`.
- [Initial LendingGuard `safe_median()` invocation](https://stellar.expert/explorer/testnet/tx/ad6063894d06a6a1abbd130a0d57a6ba9052d9cff14363085d86ba661c70793b): **Successful**, ledger `6529357`, returned median `4966904002341`.
- [Current LendingGuard `safe_median_with_oracles()` invocation](https://stellar.expert/explorer/testnet/tx/a71a7e20bddbf8dd01cdae48534e0f12a08624ce6edbc73ad86bf335aec6ec1b): **Successful**, ledger `6529800`, returned median `4975663628416` using explicit oracle addresses.

These are separate real submitted Testnet transactions. The dashboard itself still uses RPC simulation and does not submit transactions. Machine-readable snapshots are in [`demo/onchain-guard.json`](demo/onchain-guard.json), [`demo/onchain-lending-guard.json`](demo/onchain-lending-guard.json), and [`demo/onchain-lending-guard-with-oracles.json`](demo/onchain-lending-guard-with-oracles.json).

The included Node server simulates `guard_btc()` through Stellar RPC. Simulation is read-only: it does not require a wallet, signature, or transaction fee.

### Oracle contracts used

| Provider | Testnet contract | Feed / interface |
| --- | --- | --- |
| Reflector | `CCYOZJCOPG34LLQQ7N24YXBM7LL62R7ONMZ3G6WZAAYPB5OYKOMJRN63` | `lastprice(Asset::Other("BTC"))`, SEP-40 |
| Chainlink | `CBUF6IADAWPWIDWRTHJNINKXHG2UTIQ6TU2F2HRAXWAI7OT3KJPKK6O4` | `latest_round(BTC/USD data_id, 18)` |
| RedStone | `CA4ANRUJLWRNEY6JT46LP2O7YM2R7HJWYWWIQUPW3WQEYXTV7GHIPC3L` | `read_price_data()` for BTC/USD |

Chainlink BTC/USD Feed ID (without `0x`):

```text
01a0b4d920000332000000000000000000000000000000000000000000000000
```

## How it works

```text
Reflector ─┐
Chainlink ─┼─> Price Guard Soroban contract
RedStone ──┘       |
                   +-- normalize to 8 decimals
                   +-- median of 3 prices
                   +-- max/min dispersion in basis points
                   +-- timestamp freshness check
                   +-- Safe / Stale / Dispersion / Invalid report
                              |
                              v
                  LendingGuard.safe_median[_with_oracles]()
                  returns median only for Safe;
                  otherwise returns UnsafePrice
```

The contract currently uses these MVP thresholds:

- Maximum price dispersion: **100 basis points (1%)**.
- Maximum data age: **7,200 seconds (2 hours)**. This is intentionally longer than a production market-data threshold because the public Testnet feeds have longer update heartbeats.
- Output precision: **8 decimal places**.

`guard_btc_with_oracles(...)` accepts explicit oracle addresses, so another deployment can supply mainnet addresses without changing the aggregation logic.

## Repository layout

```text
price-guard/
├── .github/workflows/ci.yml     # Rust tests, Wasm build and dashboard checks
├── contracts/price_guard/       # Rust/Soroban workspace
│   └── contracts/
│       ├── price_guard/         # aggregation and guard logic
│       └── lending_guard/       # on-chain DeFi consumer example
├── api/index.mjs                # Vercel serverless handler
├── vercel.json                  # Vercel static + API routing
├── demo/                        # captioned MP4 and real RPC snapshots
├── public/index.html            # self-contained dashboard (no CDN)
├── server.mjs                   # Node HTTP server + Stellar RPC simulation
├── package.json
├── package-lock.json
└── .env.example
```

## Run the demo

### Requirements

- Node.js **22.12 or newer** (the project uses JavaScript SDK 17.4.0).
- npm.
- For contract development: Rust stable with the `wasm32v1-none` target and [Stellar CLI](https://developers.stellar.org/docs/tools/cli).

### Start the web app

```bash
npm install
npm start
```

Then open the local server URL shown in your terminal (by default port `3000`). The browser code uses relative `/api/...` URLs; it does not depend on a hardcoded localhost backend.

To check the dashboard inline JavaScript and required API/disclosure markers:

```bash
npm run check:dashboard
```

A public Vercel deployment is available at **https://price-guard-dashboard.vercel.app**. It serves the same dashboard and live Testnet API, including `/api/lending-guard`.

### Demo video

[Watch the 30-second captioned demo](demo/price-guard-demo.mp4). It includes RPC snapshots of `Safe` and `Stale` Testnet reports and a simulated `LendingGuard.safe_median()` result. The dashboard and demo generator do not submit on-chain transactions. Snapshot JSON files and the generator are in [`demo/`](demo/).

Useful environment variables:

```bash
cp .env.example .env
# Edit .env locally if needed. Never commit real secrets.
npm start
```

The server currently defaults to the deployed Testnet contracts above. Set `PRICE_GUARD_CONTRACT_ID` and `LENDING_GUARD_CONTRACT_ID` to use other deployments. The dashboard also calls `GET /api/lending-guard`, which simulates `LendingGuard.safe_median(price_guard)` and displays `UnsafePrice` when the current report is unsafe.

### Build and test the contract

```bash
cd contracts/price_guard
cargo test --workspace
stellar contract build
```

On a memory-constrained machine, reduce host-test resource usage:

```bash
CARGO_PROFILE_TEST_DEBUG=0 CARGO_BUILD_JOBS=1 cargo test --workspace
```

The optimized Wasm is written to:

```text
target/wasm32v1-none/release/price_guard.wasm
target/wasm32v1-none/release/lending_guard.wasm
```

### Deploy your own Testnet instance

Use your own testnet identity. Do not paste private keys or seed phrases into the repository or chat.

```bash
stellar keys generate deployer --network testnet
stellar keys fund deployer --network testnet
cd contracts/price_guard
stellar contract deploy \
  --wasm target/wasm32v1-none/release/price_guard.wasm \
  --source deployer \
  --network testnet
```

To inspect the read-only result with the CLI, use any funded Testnet public account as the simulation source:

```bash
stellar contract invoke \
  --id CBVNBWDFNHOKF7SPWU6WAOEHR54UOEHCXOXS4UL7OUYG7WT5PKA6DGRY \
  --source-account YOUR_TESTNET_PUBLIC_KEY \
  --network testnet \
  --send=no \
  -- guard_btc
```

## Guard report

The contract returns:

- `asset`: `BTC`.
- `quotes`: provider, normalized price, source timestamp and source decimals.
- `median_price`, `min_price`, `max_price`.
- `deviation_bps` and `max_deviation_bps`.
- `oldest_timestamp`, `newest_timestamp`, `checked_at`, `max_age_seconds`.
- `status`: `Safe`, `Stale`, `Dispersion`, or `Invalid`.

A non-safe status is a deliberate protection result, not a hidden failure. The dashboard displays the underlying quotes so judges can verify the calculation.

`LendingGuard.safe_median(price_guard)` calls the default report entrypoint on-chain. `safe_median_with_oracles(price_guard, reflector, chainlink, redstone)` calls the configurable entrypoint with explicit oracle contracts. Both return `median_price` only when `status == Safe`; `Stale`, `Dispersion`, and `Invalid` return `UnsafePrice`, giving a DeFi consumer a simple blocking primitive.

## MVP limitations and security notes

- Testnet only; no mainnet deployment is claimed.
- `LendingGuard` supports both the default `guard_btc()` and explicit-oracle `guard_btc_with_oracles()` entrypoints. Caller-supplied guard and oracle addresses still need to be pinned and validated for a production integration.
- BTC/USD is the initial use case. Asset-specific feed IDs still need configuration for other pairs.
- Thresholds are configurable in source and visible in the report; they are not a substitute for a protocol-specific risk review.
- The contract is read-only and does not custody assets. It is not a complete lending protocol.
- Public Testnet oracle data can be delayed or unavailable. The demo reports RPC/simulation errors rather than inventing prices.
- RedStone's package timestamp is milliseconds and is converted to seconds for the report. Reflector supplies its own decimal precision; Chainlink uses 18 decimals for this feed.
- The contract interfaces are minimal interfaces for the public providers; see the linked provider documentation for full specifications.

## Submission pitch and demo script

See [SUBMISSION.md](SUBMISSION.md) for the pitch and [DORAHACKS_SUBMISSION.md](DORAHACKS_SUBMISSION.md) for form-ready English text. The repository also includes a [30-second demo video](demo/price-guard-demo.mp4).

## Submission checklist

Before submitting to DoraHacks:

1. Publish this directory as a **public GitHub/GitLab/Bitbucket repository**.
2. Keep the source, `README.md`, tests and deployment references.
3. Verify the contract ID and transaction hashes on Stellar Testnet.
4. Make sure `How to run` / `npm start` works from a clean checkout.
5. Add a live demo URL if available; a demo video is optional.
6. Submit before **January 1, 2027 at 12:00 UTC−5** (the DoraHacks countdown is authoritative).
7. Review the [official rules](https://dorahacks.io/hackathon/stellar-hacks-full-orbit/rules), including eligibility and winner verification.

Only work performed during the hackathon submission period is scored. Do not present pre-existing code or mocked on-chain evidence as new work.

## References

- [Hackathon details and judging](https://dorahacks.io/hackathon/stellar-hacks-full-orbit/detail)
- [Hackathon inspiration ideas](https://dorahacks.io/hackathon/stellar-hacks-full-orbit/ideas)
- [Stellar oracle providers](https://developers.stellar.org/docs/data/oracles/oracle-providers)
- [Reflector SEP-40 interface](https://reflector.network/docs/interface)
- [Chainlink Stellar Data Feeds](https://docs.chain.link/data-feeds/stellar/using-data-feeds-on-chain)
- [Stellar RPC simulation guide](https://developers.stellar.org/docs/build/guides/transactions/simulateTransaction-Deep-Dive)

## License

MIT — see [LICENSE](LICENSE).
