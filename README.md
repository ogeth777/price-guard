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

- **Current hardened Price Guard contract:** `CCXTBREDHR2SRDXJ3JNDOTVASE4PQNPNSTSX6YDIJ6VBSZKC2BWPASBM`
- **Network:** Stellar Testnet
- **Read functions:** `guard_btc()` and `guard_btc_with_oracles(...)`; Chainlink decimals are read from the feed.
- **Upload transaction:** [`838321b912f95a573996967742893d82535c4566b29e3bf896f2fdf667d4fb33`](https://stellar.expert/explorer/testnet/tx/838321b912f95a573996967742893d82535c4566b29e3bf896f2fdf667d4fb33)
- **Contract creation transaction:** [`5445724d793f7b064e44f8b6ed49a0ca88504b994a537268dd22c04bcaffccab`](https://stellar.expert/explorer/testnet/tx/5445724d793f7b064e44f8b6ed49a0ca88504b994a537268dd22c04bcaffccab)
- **Contract explorer:** [View on Stellar Expert](https://stellar.expert/explorer/testnet/contract/CCXTBREDHR2SRDXJ3JNDOTVASE4PQNPNSTSX6YDIJ6VBSZKC2BWPASBM)
- **Current hardened LendingGuard consumer contract:** `CCVFM4YSIHVBH5ZXE4CZSTPF6HACGF2LLRIAREX6HUYS2ZSB2J23JAV2`
- **Consumer functions:** `safe_median(price_guard)` and `safe_median_with_oracles(price_guard, reflector, chainlink, redstone)` — return the median only for a valid, fresh `Safe` report; unsafe reports return `UnsafePrice`, malformed Safe reports return `InvalidReport`.
- **Current consumer upload transaction:** [`60e08f66af33dd6a37054a44428b39faf17b7d5f1594f3669d78f8afd0c10b03`](https://stellar.expert/explorer/testnet/tx/60e08f66af33dd6a37054a44428b39faf17b7d5f1594f3669d78f8afd0c10b03)
- **Current consumer creation transaction:** [`8e4fed9a891d5767ca23093d34512071028210da4d412da154653d32b329517b`](https://stellar.expert/explorer/testnet/tx/8e4fed9a891d5767ca23093d34512071028210da4d412da154653d32b329517b)
- **Current consumer explorer:** [View on Stellar Expert](https://stellar.expert/explorer/testnet/contract/CCVFM4YSIHVBH5ZXE4CZSTPF6HACGF2LLRIAREX6HUYS2ZSB2J23JAV2)
- Previous deployments and their invocation evidence are retained in [`demo/`](demo/).

The current Price Guard and consumer creation transactions were checked on Stellar Expert and are **Successful**: Price Guard in ledger `6529984` and LendingGuard in ledger `6529988`.

### Real invocation evidence

- [Current Price Guard `guard_btc()` invocation](https://stellar.expert/explorer/testnet/tx/3786ce9be8e01f1dd03aa551d8f64097317408db11b2212e7779da2bf531b5cc): **Successful**, ledger `6529986`, returned `Safe` with feed-reported Chainlink decimals.
- [Current LendingGuard `safe_median()` invocation](https://stellar.expert/explorer/testnet/tx/fb4a2450342211af205bae34e26d78da62da2037db718c776682dcad0f39a301): **Successful**, ledger `6530090`, returned median `4984090423439` after report validation through the default Price Guard entrypoint.
- [Current LendingGuard `safe_median_with_oracles()` invocation](https://stellar.expert/explorer/testnet/tx/267e5167acd0fc75a022fa2f0a4dbda7acc13cb6a670b7acae1b81f08c5bd4ee): **Successful**, ledger `6529990`, returned median `4975239054308` after report validation through the explicit-oracle entrypoint.

These are separate real submitted Testnet transactions. The dashboard itself still uses RPC simulation and does not submit transactions. Current machine-readable snapshots are in [`demo/onchain-guard-hardened.json`](demo/onchain-guard-hardened.json), [`demo/onchain-lending-guard-default-hardened.json`](demo/onchain-lending-guard-default-hardened.json), and [`demo/onchain-lending-guard-hardened.json`](demo/onchain-lending-guard-hardened.json); earlier snapshots remain in the same directory.

The included Node server simulates `guard_btc()` through Stellar RPC. Simulation is read-only: it does not require a wallet, signature, or transaction fee.

### Oracle contracts used

| Provider | Testnet contract | Feed / interface |
| --- | --- | --- |
| Reflector | `CCYOZJCOPG34LLQQ7N24YXBM7LL62R7ONMZ3G6WZAAYPB5OYKOMJRN63` | `lastprice(Asset::Other("BTC"))`, SEP-40 |
| Chainlink | `CBUF6IADAWPWIDWRTHJNINKXHG2UTIQ6TU2F2HRAXWAI7OT3KJPKK6O4` | `decimals(data_id)` and `latest_round(data_id, decimals)` |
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
  --id CCXTBREDHR2SRDXJ3JNDOTVASE4PQNPNSTSX6YDIJ6VBSZKC2BWPASBM \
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

`LendingGuard.safe_median(price_guard)` calls the default report entrypoint on-chain. `safe_median_with_oracles(price_guard, reflector, chainlink, redstone)` calls the configurable entrypoint with explicit oracle contracts. Both validate the report and return `median_price` only for a valid, fresh `Safe` report; `Stale`, `Dispersion`, and `Invalid` return `UnsafePrice`, and malformed Safe reports return `InvalidReport`, giving a DeFi consumer a simple blocking primitive.

## MVP limitations and security notes

- Testnet only; no mainnet deployment is claimed.
- `LendingGuard` validates report structure, aggregation fields, ledger timestamp and freshness before returning a Safe median. Caller-supplied guard and oracle addresses still need to be pinned and validated for a production integration.
- BTC/USD is the initial use case. Asset-specific feed IDs still need configuration for other pairs.
- Thresholds are configurable in source and visible in the report; they are not a substitute for a protocol-specific risk review.
- The contract is read-only and does not custody assets. It is not a complete lending protocol.
- Public Testnet oracle data can be delayed or unavailable. The demo reports RPC/simulation errors rather than inventing prices.
- RedStone's package timestamp is milliseconds and is converted to seconds for the report. Reflector and Chainlink decimal precision is read from their contracts rather than hardcoded.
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
