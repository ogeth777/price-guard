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
- **Current pinned LendingGuard consumer contract:** `CASLNJEWLJVW73JBFWXC43H5WPWR5XGLFIVJXEKP5R5F6TMWMSHFDB44`
- **Consumer functions:** `config()`, `safe_median(price_guard)` and `safe_median_with_oracles(price_guard, reflector, chainlink, redstone)` — return the median only for a valid, fresh `Safe` report; unsafe reports return `UnsafePrice`, malformed Safe reports return `InvalidReport`, and substituted guard/oracle addresses return `InvalidAddress`.
- **Current consumer upload transaction:** [`ad10aa1d803ec14c17e9d814d34598b95fd6982355e9c60fa5747dbef0af18d1`](https://stellar.expert/explorer/testnet/tx/ad10aa1d803ec14c17e9d814d34598b95fd6982355e9c60fa5747dbef0af18d1)
- **Current consumer creation transaction:** [`9218730f486efa27c20a9c1eb116c6fa88070e12e603a304ed3155b115738f45`](https://stellar.expert/explorer/testnet/tx/9218730f486efa27c20a9c1eb116c6fa88070e12e603a304ed3155b115738f45)
- **Current consumer explorer:** [View on Stellar Expert](https://stellar.expert/explorer/testnet/contract/CASLNJEWLJVW73JBFWXC43H5WPWR5XGLFIVJXEKP5R5F6TMWMSHFDB44)
- Previous deployments and their invocation evidence are retained in [`demo/`](demo/).

The current Price Guard and consumer creation transactions were checked on Stellar Expert and are **Successful**: Price Guard in ledger `6529984` and LendingGuard in ledger `6530471`.

### Real invocation evidence

- [Current Price Guard `guard_btc()` invocation](https://stellar.expert/explorer/testnet/tx/3786ce9be8e01f1dd03aa551d8f64097317408db11b2212e7779da2bf531b5cc): **Successful**, ledger `6529986`, returned `Safe` with feed-reported Chainlink decimals.
- [Current pinned LendingGuard `safe_median()` invocation](https://stellar.expert/explorer/testnet/tx/bd5e8caaf8112cd465ad96cc9a831dd8d0b938c8367403eb36000847937dbd31): **Successful**, ledger `6530475`, returned median `4984090423439` after pinned-address and report validation through the default Price Guard entrypoint.
- [Current pinned LendingGuard `safe_median_with_oracles()` invocation](https://stellar.expert/explorer/testnet/tx/f5670550ff94be4b79d9a815fce40a702d1e26368563db5738c6dfca6df65643): **Successful**, ledger `6530477`, returned median `4984090423439` after pinned guard/oracle and report validation through the explicit-oracle entrypoint.

These are separate real submitted Testnet transactions. The dashboard itself still uses RPC simulation and does not submit transactions. Current machine-readable snapshots are in [`demo/onchain-guard-hardened.json`](demo/onchain-guard-hardened.json), [`demo/onchain-lending-guard-pinned-default.json`](demo/onchain-lending-guard-pinned-default.json), and [`demo/onchain-lending-guard-pinned-oracles.json`](demo/onchain-lending-guard-pinned-oracles.json); earlier snapshots remain in the same directory.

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

### Pinned Testnet consumer configuration

`LendingGuard.config()` returns the pinned Price Guard, Reflector, Chainlink and RedStone addresses. Both consumer methods validate those addresses before calling Price Guard; a mismatch returns `InvalidAddress`.

The dashboard reads the same public configuration through `/api/config`. The explicit-oracle simulation is available at `/api/lending-guard?mode=oracles`; the default remains `/api/lending-guard`.

These are Testnet pins, not a mainnet configuration. Changing them requires a new reviewed deployment and new invocation evidence.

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

The server defaults to the deployed Testnet contracts above. `REFLECTOR_CONTRACT_ID`, `CHAINLINK_CONTRACT_ID` and `REDSTONE_CONTRACT_ID` must match the pins returned by `LendingGuard.config()`. Changing the Price Guard or consumer deployment requires a matching new LendingGuard deployment; simply overriding the server IDs is not enough. The dashboard calls `GET /api/lending-guard` for the default simulation and `GET /api/lending-guard?mode=oracles` for the explicit-oracle simulation.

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

### Deploy a different Testnet configuration

Use your own Testnet identity. Do not paste private keys or seed phrases into the repository or chat. The shipped LendingGuard is intentionally pinned to the Price Guard and oracle IDs above. To use a different configuration, deploy Price Guard, update the four `*_TESTNET` constants in `contracts/lending_guard/src/lib.rs` to match that deployment and the oracle IDs, then rebuild and deploy LendingGuard. Do not simply override the server IDs.

```bash
stellar keys generate deployer --network testnet
stellar keys fund deployer --network testnet
cd contracts/price_guard
stellar contract deploy \
  --wasm target/wasm32v1-none/release/price_guard.wasm \
  --source deployer \
  --network testnet
# Update the LendingGuard Testnet constants to match the deployment above.
stellar contract build --package lending_guard
stellar contract deploy \
  --wasm target/wasm32v1-none/release/lending_guard.wasm \
  --source deployer \
  --network testnet
```

For the published configuration, inspect the read-only result with the CLI using any funded Testnet public account as the simulation source:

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

`LendingGuard.safe_median(price_guard)` calls the default report entrypoint on-chain. `safe_median_with_oracles(price_guard, reflector, chainlink, redstone)` calls the explicit entrypoint with the pinned Testnet oracle contracts. Both validate addresses and the report, and return `median_price` only for a valid, fresh `Safe` report; `Stale`, `Dispersion`, and `Invalid` return `UnsafePrice`, malformed Safe reports return `InvalidReport`, and substituted addresses return `InvalidAddress`, giving a DeFi consumer a simple blocking primitive.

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
ENSE](LICENSE).
