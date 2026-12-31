# Integrating Price Guard in a Soroban protocol

Price Guard is a read-only safety primitive, not a lending protocol. This guide describes the intended integration pattern for a Soroban lending or trading developer evaluating the Testnet MVP.

## 1. Pin the configuration at deployment

Deploy the protocol with explicit, reviewed Price Guard and oracle addresses. Do not accept an arbitrary guard or oracle address from a user transaction. `LendingGuard` validates its pinned Price Guard and oracle addresses and returns `InvalidAddress` for substitutions.

The current Testnet pins are:

- Price Guard: `CCI54PCZUTMUYYOOVWDUI4NR2EETRHYX44ESASJYNVQS7VKDQVCDNAAH`
- LendingGuard: `CDMFIOZ6GZYF7KHLDDJAFMWFMFQ4LYS4B2VAELGMW6TTZE6EWKTRKBHK`
- Reflector: `CCYOZJCOPG34LLQQ7N24YXBM7LL62R7ONMZ3G6WZAAYPB5OYKOMJRN63`
- Chainlink: `CBUF6IADAWPWIDWRTHJNINKXHG2UTIQ6TU2F2HRAXWAI7OT3KJPKK6O4`
- RedStone: `CA4ANRUJLWRNEY6JT46LP2O7YM2R7HJWYWWIQUPW3WQEYXTV7GHIPC3L`

Verify the deployed contract IDs and real invocation transactions using the links in `README.md` and the machine-readable manifest `demo/onchain-current.json`.

## 2. Call the consumer before using a price

Use `LendingGuard.safe_median(price_guard)` for the default pinned entrypoint, or `safe_median_with_oracles(...)` when the integration explicitly verifies all pinned oracle addresses.

The consumer returns a median only for a valid, fresh `Safe` report. It also checks report structure, aggregation fields, ledger timestamp, freshness and pinned risk thresholds. A protocol should treat the returned value as an input to its own risk policy, not as a complete lending decision.

## 3. Handle every result explicitly

| Result | Required protocol behavior |
| --- | --- |
| `Ok(median)` | The guarded median is available. Continue only with the protocol's own liquidity, collateral and risk checks. |
| `Err(UnsafePrice)` | Stop the pre-trade, pre-liquidation or valuation action. Do not use the median. |
| `Err(InvalidReport)` | Stop and investigate the guard/report. Do not weaken thresholds or bypass validation to make the call succeed. |
| `Err(InvalidAddress)` | Treat this as a configuration error. Stop and review the pinned addresses. |
| Transaction or network failure | Do not invent a price. Inspect the real transaction status on Stellar Expert and retry through an approved Testnet account and provider. |

The public evidence dashboard presents contract IDs and real transaction links. The repository also contains the Rust source, tests and the machine-readable manifest `demo/onchain-current.json`.

## 4. Verify before integrating

From a clean checkout:

```bash
npm install
npm run check:dashboard
cd contracts/price_guard
cargo test --workspace
```

Then inspect the evidence dashboard and the real transaction links. To reproduce an invocation, use your own funded Testnet account and Stellar CLI to submit a real transaction and verify its hash and status on Stellar Expert.

## Scope and security limits

- Current deployment is Stellar Testnet with BTC/USD feeds only.
- The MVP thresholds are 100 basis points of dispersion and 7,200 seconds of quote age. They are Testnet settings, not a production risk recommendation.
- `LendingGuard` is a consumer example, not an adopted lending protocol and not a complete DeFi application.
- No mainnet deployment, formal security audit or real-world adoption is claimed.
- A production integration needs protocol-specific risk review, reviewed oracle configuration and a separately reviewed deployment.
