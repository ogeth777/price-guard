# Price Guard

**Multi-oracle BTC/USD price protection for Stellar.**  
Built for [Stellar Hacks: Full Orbit](https://dorahacks.io/hackathon/stellar-hacks-full-orbit/detail).

![CI](https://github.com/ogeth777/price-guard/actions/workflows/ci.yml/badge.svg)

Price Guard is a read-only Soroban contract that reads three oracle contracts directly, normalizes their numeric precisions, and returns a guarded BTC/USD price. It does not accept prices from a user and does not move funds. LendingGuard demonstrates how another Soroban contract can consume the guarded median only for a valid, fresh `Safe` report.

The project is deliberately scoped as a working Testnet MVP rather than an unfinished moonshot. The public dashboard is an **evidence dashboard**: it presents deployed contract IDs and real submitted Testnet transaction links, not generated price quotes.

For the target-user integration pattern and required handling of `Safe`, `UnsafePrice`, `InvalidReport` and `InvalidAddress`, see [INTEGRATION.md](INTEGRATION.md).

## Live Testnet deployment

- **Current pinned Price Guard contract:** `CCI54PCZUTMUYYOOVWDUI4NR2EETRHYX44ESASJYNVQS7VKDQVCDNAAH`
- **Current hardened LendingGuard consumer:** `CDMFIOZ6GZYF7KHLDDJAFMWFMFQ4LYS4B2VAELGMW6TTZE6EWKTRKBHK`
- **Network:** Stellar Testnet
- **Price Guard functions:** `config()`, `guard_btc()` and `guard_btc_with_oracles(...)`.
- **LendingGuard functions:** `config()`, `safe_median(price_guard)` and `safe_median_with_oracles(...)`.
- **Current machine-readable evidence:** [`demo/onchain-current.json`](demo/onchain-current.json). Previous consumer deployment and invocation evidence is retained under `previous_lending_guard`.

### Real invocation evidence

These are separate real submitted Testnet transactions, verified on Stellar Expert:

- [Price Guard `guard_btc()` invocation](https://stellar.expert/explorer/testnet/tx/3c4bf652370e71d8097ed4f1f83c94ed9a08ff41fa5aa1e2ef9701c113347696): **Successful**, ledger `6530625`.
- [Price Guard `guard_btc_with_oracles()` invocation](https://stellar.expert/explorer/testnet/tx/afbb28ae0e1dfb0dde373aa2bab95ac18ab6f380e3156b061b27c1817eea5596): **Successful**, ledger `6530626`.
- [Hardened LendingGuard `safe_median()` invocation](https://stellar.expert/explorer/testnet/tx/62990d62b7808ab7e4ceafc3129d20c1d7d0bf321869dcef68e001dd861e970e): **Successful**, ledger `6538370`.
- [Hardened LendingGuard `safe_median_with_oracles()` invocation](https://stellar.expert/explorer/testnet/tx/436de224d31dff01ddeca9fb798de07f7c3f53e4575cda98f10cb00b8f0a694d): **Successful**, ledger `6538372`.

### Deployment evidence

- Price Guard WASM upload: [`8c961f17b6ef29825af6eb12b1aebab553151c7bdb39cea5595f236633025636`](https://stellar.expert/explorer/testnet/tx/8c961f17b6ef29825af6eb12b1aebab553151c7bdb39cea5595f236633025636)
- Price Guard creation: [`7075d7cf0699e444b92478f5693d2c3e1b06b1779b03e70d122c37d9f4613209`](https://stellar.expert/explorer/testnet/tx/7075d7cf0699e444b92478f5693d2c3e1b06b1779b03e70d122c37d9f4613209), Successful in ledger `6530616`.
- LendingGuard WASM upload: [`c6082b933b44a0f59e95d62db9eddad0702c00320d554913d265c18b948c25a1`](https://stellar.expert/explorer/testnet/tx/c6082b933b44a0f59e95d62db9eddad0702c00320d554913d265c18b948c25a1)
- LendingGuard creation: [`781d5e2055e0722cde9954d2569ae6c478be2ba456177a2a5076ab108ae7daa5`](https://stellar.expert/explorer/testnet/tx/781d5e2055e0722cde9954d2569ae6c478be2ba456177a2a5076ab108ae7daa5), Successful in ledger `6538367`.

## Oracle contracts used

| Provider | Testnet contract | Feed / interface |
| --- | --- | --- |
| Reflector | `CCYOZJCOPG34LLQQ7N24YXBM7LL62R7ONMZ3G6WZAAYPB5OYKOMJRN63` | `lastprice(Asset::Other("BTC"))`, SEP-40 |
| Chainlink | `CBUF6IADAWPWIDWRTHJNINKXHG2UTIQ6TU2F2HRAXWAI7OT3KJPKK6O4` | `decimals(data_id)` and `latest_round(data_id, decimals)` |
| RedStone | `CA4ANRUJLWRNEY6JT46LP2O7YM2R7HJWYWWIQUPW3WQEYXTV7GHIPC3L` | `read_price_data()` for BTC/USD |

Chainlink BTC/USD Feed ID (without `0x`):

```text
01a0b4d920000332000000000000000000000000000000000000000000000000
```

## Pinned Testnet configuration

`PriceGuard.config()` returns the pinned Reflector, Chainlink and RedStone addresses plus output decimals, dispersion and freshness settings. `guard_btc_with_oracles()` rejects substituted oracle addresses with `InvalidOracle`.

`LendingGuard.config()` returns the pinned Price Guard, Reflector, Chainlink and RedStone addresses. Both consumer methods validate those addresses before calling Price Guard; a mismatch returns `InvalidAddress`.

These are Testnet pins, not a mainnet configuration. Changing them requires a new reviewed deployment and new real invocation evidence.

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
                  returns median only for a valid, fresh Safe report;
                  otherwise returns an explicit error.
```

The contract currently uses these MVP thresholds:

- Maximum price dispersion: **100 basis points (1%)**.
- Maximum data age: **7,200 seconds (2 hours)**. This is intentionally longer than a production market-data threshold because the public Testnet feeds have longer update heartbeats.
- Output precision: **8 decimal places**.

## Guard report

The contract returns:

- `asset`: `BTC`.
- `quotes`: provider, normalized price, source timestamp and source decimals.
- `median_price`, `min_price`, `max_price`.
- `deviation_bps` and `max_deviation_bps`.
- `oldest_timestamp`, `newest_timestamp`, `checked_at`, `max_age_seconds`.
- `status`: `Safe`, `Stale`, `Dispersion`, or `Invalid`.

`LendingGuard.safe_median()` calls the default report entrypoint on-chain. `safe_median_with_oracles()` calls the explicit entrypoint with the pinned Testnet oracle contracts. Both validate addresses, report structure, aggregation fields, ledger timestamp, freshness and pinned risk thresholds. They return the median only for a valid, fresh `Safe` report; unsafe reports return `UnsafePrice`, malformed Safe reports or non-pinned thresholds return `InvalidReport`, and substituted addresses return `InvalidAddress`.

## Repository layout

```text
price-guard/
├── .github/workflows/ci.yml     # Rust tests, Wasm build and static dashboard checks
├── contracts/price_guard/       # Rust/Soroban workspace
│   └── contracts/
│       ├── price_guard/         # aggregation and guard logic
│       └── lending_guard/       # on-chain DeFi consumer example
├── INTEGRATION.md               # target-user integration and error handling
├── vercel.json                  # static evidence dashboard deployment
├── demo/                        # real deployment and invocation manifest
├── public/index.html            # static on-chain evidence dashboard
├── scripts/check-dashboard.mjs  # evidence and static-server checks
├── server.mjs                   # dependency-free static file server
├── package.json
├── package-lock.json
└── .env.example                 # optional PORT only; no secrets
```

## Run the evidence dashboard

### Requirements

- Node.js **22.12 or newer**.
- npm.
- For contract development: Rust stable with the `wasm32v1-none` target and [Stellar CLI](https://developers.stellar.org/docs/tools/cli).

### Start the static dashboard

```bash
npm install
npm start
```

Then open the local URL shown in your terminal (by default `http://localhost:3000`). No wallet, API key or environment secret is required. The public evidence dashboard is available at **https://price-guard-dashboard.vercel.app**.

Check the static dashboard and real evidence references:

```bash
npm run check:dashboard
```

The optional `PORT` environment variable can change the local port; see `.env.example`. No other server configuration is required.

## Build and test the contracts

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

GitHub Actions runs the full Rust suite, Wasm builds and static dashboard checks. The Rust job also runs `scripts/check_wasm_hashes.py` (Python 3) to compare both freshly built Wasm SHA-256 hashes with `demo/onchain-current.json`; a mismatch fails CI instead of silently publishing different contract artifacts.

## Reproduce an on-chain invocation

Use your own funded Testnet account and Stellar CLI to submit a real transaction with the deployed contract ID and function arguments. Verify the resulting transaction hash and Successful status on [Stellar Expert](https://stellar.expert/explorer/testnet). Do not paste private keys or seed phrases into the repository or chat.

For the published configuration, the existing real invocation links above provide a direct verification path. A different network or protocol configuration requires a new reviewed deployment and new real transaction evidence.

## MVP limitations and security notes

- Testnet only; no mainnet deployment is claimed.
- `LendingGuard` validates report structure, aggregation fields, ledger timestamp and freshness before returning a Safe median. Caller-supplied guard and oracle addresses still need to be pinned and validated for a production integration.
- BTC/USD is the initial use case. Asset-specific feed IDs still need configuration for other pairs.
- Thresholds are configurable in source and visible in the report; they are not a substitute for a protocol-specific risk review.
- The contract is read-only and does not custody assets. It is not a complete lending protocol.
- Public Testnet oracle data can be delayed or unavailable. A stale result is intentionally reported rather than hidden.
- RedStone's package timestamp is milliseconds and is converted to seconds for the report. Reflector and Chainlink decimal precision is read from their contracts rather than hardcoded.
- The contract interfaces are minimal interfaces for the public providers; see the linked provider documentation for full specifications.

## Submission checklist

Before submitting to DoraHacks:

1. Publish this directory as a **public GitHub/GitLab/Bitbucket repository**.
2. Keep the source, `README.md`, tests and real deployment/invocation references.
3. Verify the contract IDs and transaction hashes on Stellar Testnet.
4. Make sure `npm install && npm start` works from a clean checkout.
5. Keep the public dashboard limited to real on-chain evidence.
6. Submit before **January 1, 2027 at 12:00 UTC−5**; the DoraHacks countdown is authoritative.
7. Review the [official rules](https://dorahacks.io/hackathon/stellar-hacks-full-orbit/rules), including eligibility and winner verification.

Only work performed during the hackathon submission period is scored. Do not present pre-existing code or borrowed on-chain evidence as new work.

## References

- [Hackathon details and judging](https://dorahacks.io/hackathon/stellar-hacks-full-orbit/detail)
- [Hackathon inspiration ideas](https://dorahacks.io/hackathon/stellar-hacks-full-orbit/ideas)
- [Stellar oracle providers](https://developers.stellar.org/docs/data/oracles/oracle-providers)
- [Reflector SEP-40 interface](https://reflector.network/docs/interface)
- [Chainlink Stellar Data Feeds](https://docs.chain.link/data-feeds/stellar/using-data-feeds-on-chain)
- [Stellar CLI documentation](https://developers.stellar.org/docs/tools/cli)
