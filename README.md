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
- **Explicit pinned-oracle entrypoint** for reproducible configuration verification and rejection of substituted feeds.

The project is deliberately scoped as a working MVP rather than an unfinished moonshot.

For the target-user integration pattern and the required handling of `Safe`, `UnsafePrice`, `InvalidReport` and `InvalidAddress`, see [INTEGRATION.md](INTEGRATION.md).

## Live Testnet deployment

- **Current pinned Price Guard contract:** `CCI54PCZUTMUYYOOVWDUI4NR2EETRHYX44ESASJYNVQS7VKDQVCDNAAH`
- **Network:** Stellar Testnet
- **Read functions:** `config()`, `guard_btc()` and `guard_btc_with_oracles(...)`; the explicit method validates pinned oracle addresses, and Chainlink decimals are read from the feed.
- **Upload transaction:** [`8c961f17b6ef29825af6eb12b1aebab553151c7bdb39cea5595f236633025636`](https://stellar.expert/explorer/testnet/tx/8c961f17b6ef29825af6eb12b1aebab553151c7bdb39cea5595f236633025636)
- **Contract creation transaction:** [`7075d7cf0699e444b92478f5693d2c3e1b06b1779b03e70d122c37d9f4613209`](https://stellar.expert/explorer/testnet/tx/7075d7cf0699e444b92478f5693d2c3e1b06b1779b03e70d122c37d9f4613209)
- **Contract explorer:** [View on Stellar Expert](https://stellar.expert/explorer/testnet/contract/CCI54PCZUTMUYYOOVWDUI4NR2EETRHYX44ESASJYNVQS7VKDQVCDNAAH)
- **Current hardened LendingGuard consumer contract:** `CDMFIOZ6GZYF7KHLDDJAFMWFMFQ4LYS4B2VAELGMW6TTZE6EWKTRKBHK`
- **Consumer functions:** `config()`, `safe_median(price_guard)` and `safe_median_with_oracles(price_guard, reflector, chainlink, redstone)` — return the median only for a valid, fresh `Safe` report; unsafe reports return `UnsafePrice`, malformed Safe reports or non-pinned risk thresholds return `InvalidReport`, and substituted guard/oracle addresses return `InvalidAddress`.
- **Current hardened consumer upload transaction:** [`c6082b933b44a0f59e95d62db9eddad0702c00320d554913d265c18b948c25a1`](https://stellar.expert/explorer/testnet/tx/c6082b933b44a0f59e95d62db9eddad0702c00320d554913d265c18b948c25a1)
- **Current hardened consumer creation transaction:** [`781d5e2055e0722cde9954d2569ae6c478be2ba456177a2a5076ab108ae7daa5`](https://stellar.expert/explorer/testnet/tx/781d5e2055e0722cde9954d2569ae6c478be2ba456177a2a5076ab108ae7daa5)
- **Current hardened consumer explorer:** [View on Stellar Expert](https://stellar.expert/explorer/testnet/contract/CDMFIOZ6GZYF7KHLDDJAFMWFMFQ4LYS4B2VAELGMW6TTZE6EWKTRKBHK)
- Previous deployments and their invocation evidence are retained in [`demo/`](demo/); the previous consumer is preserved under `previous_lending_guard` in the current manifest.

The current Price Guard and consumer creation transactions were checked on Stellar Expert and are **Successful**: Price Guard in ledger `6530616` and hardened LendingGuard in ledger `6538367`.

### Real invocation evidence

- [Current Price Guard `guard_btc()` invocation](https://stellar.expert/explorer/testnet/tx/3c4bf652370e71d8097ed4f1f83c94ed9a08ff41fa5aa1e2ef9701c113347696): **Successful**, ledger `6530625`, returned `Safe` with median `5074748400000` and feed-reported Chainlink decimals.
- [Current Price Guard `guard_btc_with_oracles()` invocation](https://stellar.expert/explorer/testnet/tx/afbb28ae0e1dfb0dde373aa2bab95ac18ab6f380e3156b061b27c1817eea5596): **Successful**, ledger `6530626`, returned the same `Safe` median after pinned-oracle validation.
- [Current hardened LendingGuard `safe_median()` invocation](https://stellar.expert/explorer/testnet/tx/62990d62b7808ab7e4ceafc3129d20c1d7d0bf321869dcef68e001dd861e970e): **Successful**, ledger `6538370`, returned median `5089089839205` after pinned-address and report validation through the default Price Guard entrypoint.
- [Current hardened LendingGuard `safe_median_with_oracles()` invocation](https://stellar.expert/explorer/testnet/tx/436de224d31dff01ddeca9fb798de07f7c3f53e4575cda98f10cb00b8f0a694d): **Successful**, ledger `6538372`, returned median `5089089839205` after pinned guard/oracle and report validation through the explicit-oracle entrypoint.

These are separate real submitted Testnet transactions. The dashboard itself still uses RPC simulation and does not submit transactions. The current machine-readable manifest is [`demo/onchain-current.json`](demo/onchain-current.json); earlier snapshots remain in the same directory.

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

### Pinned Testnet contract configuration

`PriceGuard.config()` returns the pinned Reflector, Chainlink and RedStone addresses plus output decimals, dispersion and freshness settings. `guard_btc_with_oracles()` rejects substituted oracle addresses with `InvalidOracle`.

`LendingGuard.config()` returns the pinned Price Guard, Reflector, Chainlink and RedStone addresses. Both consumer methods validate those addresses before calling Price Guard; a mismatch returns `InvalidAddress`.

The dashboard reads `/api/config`, which performs read-only RPC simulations of both `PriceGuard.config()` and `LendingGuard.config()` and reports `configVerification.status` as `verified`, `mismatch`, or `unavailable`. It does not submit transactions. All guard and consumer simulation responses include `submitted: false` and `source: "stellar-rpc-simulation"`. The explicit-oracle simulation is available at `/api/lending-guard?mode=oracles`; the default remains `/api/lending-guard`.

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

`guard_btc_with_oracles(...)` accepts the three pinned Testnet oracle addresses and rejects substitutions. A different network or protocol configuration requires a new reviewed deployment.

## Repository layout

```text
price-guard/
├── .github/workflows/ci.yml     # Rust tests, Wasm build and dashboard/offline/config checks
├── contracts/price_guard/       # Rust/Soroban workspace
│   └── contracts/
│       ├── price_guard/         # aggregation and guard logic
│       └── lending_guard/       # on-chain DeFi consumer example
├── INTEGRATION.md               # target-user integration and error handling
├── api/index.mjs                # Vercel serverless handler
├── vercel.json                  # Vercel static + API routing
├── demo/                        # captioned MP4 and real RPC snapshots
├── public/index.html       # self-contained live RPC dashboard (no CDN)
├── public/offline.html     # disclosed deterministic fixture demo (no RPC)
├── scripts/                 # dashboard, offline fixture and config regression checks
├── server.mjs                 # Node HTTP server + Stellar RPC simulation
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

To check the dashboard inline JavaScript, required API/disclosure markers, all five offline fixture scenarios and config-verification regressions (including Soroban `u64` decoding):

```bash
npm run check:dashboard
```

A public Vercel deployment is available at **https://price-guard-dashboard.vercel.app**. It serves the same dashboard and live Testnet API, including `/api/lending-guard`.

For a network-independent walkthrough, open **`/offline.html`** on the same dashboard (locally: `http://localhost:3000/offline.html`). It demonstrates Safe, Stale, Dispersion, Invalid and malformed-Safe fixtures with expected consumer outcomes. **The offline page is synthetic fixture data, not RPC or on-chain evidence.** The live dashboard and the real transaction links remain separate.

### Demo video

[Watch the 30-second captioned demo](demo/price-guard-demo.mp4). It includes historical RPC snapshots of `Safe` and `Stale` Testnet reports and a simulated `LendingGuard.safe_median()` result; it may show earlier deployment IDs, so use `demo/onchain-current.json` for current IDs. The dashboard and demo generator do not submit on-chain transactions. Snapshot JSON files and the generator are in [`demo/`](demo/).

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

Use your own Testnet identity. Do not paste private keys or seed phrases into the repository or chat. The shipped contracts are intentionally pinned to the Testnet IDs above. To use a different configuration, review and update the Price Guard constants, deploy a new Price Guard, update the Price Guard and all four oracle/guard `*_TESTNET` constants in `contracts/lending_guard/src/lib.rs` to match that deployment, then rebuild and deploy both contracts. Do not simply override the server IDs.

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
  --id CCI54PCZUTMUYYOOVWDUI4NR2EETRHYX44ESASJYNVQS7VKDQVCDNAAH \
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

`LendingGuard.safe_median(price_guard)` calls the default report entrypoint on-chain. `safe_median_with_oracles(price_guard, reflector, chainlink, redstone)` calls the explicit entrypoint with the pinned Testnet oracle contracts. Both validate addresses, report structure, aggregation fields, ledger timestamp, freshness and pinned risk thresholds, and return `median_price` only for a valid, fresh `Safe` report; `Stale`, `Dispersion`, and `Invalid` return `UnsafePrice`, malformed Safe reports or non-pinned thresholds return `InvalidReport`, and substituted addresses return `InvalidAddress`, giving a DeFi consumer a simple blocking primitive.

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
5. Add a live demo URL if available; a demo video is optional. Keep `/offline.html` explicitly labeled as synthetic fixture data, not on-chain evidence.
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
