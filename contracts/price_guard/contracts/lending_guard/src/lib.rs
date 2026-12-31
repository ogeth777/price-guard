#![no_std]

use soroban_sdk::{
    contract, contractclient, contracterror, contractimpl, contracttype, Address, Env, Symbol, Vec,
};

// Testnet pins are intentionally compile-time configuration. Changing them
// requires a new LendingGuard deployment and fresh invocation evidence.
const PRICE_GUARD_TESTNET: &str = "CCI54PCZUTMUYYOOVWDUI4NR2EETRHYX44ESASJYNVQS7VKDQVCDNAAH";
const REFLECTOR_TESTNET: &str = "CCYOZJCOPG34LLQQ7N24YXBM7LL62R7ONMZ3G6WZAAYPB5OYKOMJRN63";
const CHAINLINK_TESTNET: &str = "CBUF6IADAWPWIDWRTHJNINKXHG2UTIQ6TU2F2HRAXWAI7OT3KJPKK6O4";
const REDSTONE_TESTNET_BTC: &str = "CA4ANRUJLWRNEY6JT46LP2O7YM2R7HJWYWWIQUPW3WQEYXTV7GHIPC3L";

// The consumer must enforce the same risk policy as the pinned Price Guard.
// Report fields are data from an external contract and must not be trusted as
// the consumer's risk configuration.
const MAX_DEVIATION_BPS: u32 = 100;
const MAX_AGE_SECONDS: u64 = 7_200;

// These types mirror Price Guard's public GuardReport interface so a consumer
// contract can call it directly without an off-chain adapter.
#[contracttype]
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct PriceQuote {
    pub provider: Symbol,
    pub price: i128,
    pub timestamp: u64,
    pub source_decimals: u32,
}

#[contracttype]
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum GuardStatus {
    Safe,
    Stale,
    Dispersion,
    Invalid,
}

#[contracttype]
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct GuardReport {
    pub asset: Symbol,
    pub quotes: Vec<PriceQuote>,
    pub median_price: i128,
    pub min_price: i128,
    pub max_price: i128,
    pub deviation_bps: u32,
    pub max_deviation_bps: u32,
    pub oldest_timestamp: u64,
    pub newest_timestamp: u64,
    pub checked_at: u64,
    pub max_age_seconds: u64,
    pub status: GuardStatus,
}

#[contracttype]
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ConsumerConfig {
    pub price_guard: Address,
    pub reflector: Address,
    pub chainlink: Address,
    pub redstone: Address,
}

#[contractclient(name = "PriceGuardClient")]
pub trait PriceGuard {
    fn guard_btc() -> GuardReport;

    fn guard_btc_with_oracles(
        reflector: Address,
        chainlink: Address,
        redstone: Address,
    ) -> GuardReport;
}

#[contracterror]
#[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[repr(u32)]
pub enum ConsumerError {
    UnsafePrice = 1,
    InvalidReport = 2,
    InvalidAddress = 3,
}

fn pinned_config(env: &Env) -> ConsumerConfig {
    ConsumerConfig {
        price_guard: Address::from_str(env, PRICE_GUARD_TESTNET),
        reflector: Address::from_str(env, REFLECTOR_TESTNET),
        chainlink: Address::from_str(env, CHAINLINK_TESTNET),
        redstone: Address::from_str(env, REDSTONE_TESTNET_BTC),
    }
}

fn validate_price_guard(env: &Env, price_guard: &Address) -> Result<(), ConsumerError> {
    let expected = pinned_config(env);
    if price_guard == &expected.price_guard {
        Ok(())
    } else {
        Err(ConsumerError::InvalidAddress)
    }
}

fn validate_oracles(
    env: &Env,
    reflector: &Address,
    chainlink: &Address,
    redstone: &Address,
) -> Result<(), ConsumerError> {
    let expected = pinned_config(env);
    if reflector == &expected.reflector
        && chainlink == &expected.chainlink
        && redstone == &expected.redstone
    {
        Ok(())
    } else {
        Err(ConsumerError::InvalidAddress)
    }
}

fn median3(a: i128, b: i128, c: i128) -> i128 {
    if a > b {
        if b > c {
            b
        } else if a > c {
            c
        } else {
            a
        }
    } else if a > c {
        a
    } else if b > c {
        c
    } else {
        b
    }
}

fn calculate_deviation_bps(min_price: i128, max_price: i128, median_price: i128) -> Option<u32> {
    if min_price <= 0 || max_price < min_price || median_price <= 0 {
        return None;
    }
    let spread = max_price.checked_sub(min_price)? as u128;
    let median = median_price as u128;
    let scaled = spread.checked_mul(10_000)?;
    Some((scaled / median).min(u32::MAX as u128) as u32)
}

/// Check that a Safe report is internally consistent and belongs to this ledger.
/// This prevents a guard from returning a plausible-looking but fabricated median.
fn validate_report(env: &Env, report: &GuardReport) -> Result<(), ConsumerError> {
    if report.asset != Symbol::new(env, "BTC")
        || report.quotes.len() != 3
        || report.checked_at == 0
        || report.checked_at != env.ledger().timestamp()
        || report.max_deviation_bps != MAX_DEVIATION_BPS
        || report.max_age_seconds != MAX_AGE_SECONDS
    {
        return Err(ConsumerError::InvalidReport);
    }

    let mut prices = [0i128; 3];
    let mut timestamps = [0u64; 3];
    for (index, quote) in report.quotes.iter().enumerate() {
        let expected_provider = match index {
            0 => "Reflector",
            1 => "Chainlink",
            _ => "RedStone",
        };
        if quote.provider != Symbol::new(env, expected_provider)
            || quote.price <= 0
            || quote.timestamp == 0
            || quote.timestamp > report.checked_at
        {
            return Err(ConsumerError::InvalidReport);
        }
        prices[index] = quote.price;
        timestamps[index] = quote.timestamp;
    }

    let min_price = prices[0].min(prices[1]).min(prices[2]);
    let max_price = prices[0].max(prices[1]).max(prices[2]);
    let median_price = median3(prices[0], prices[1], prices[2]);
    let oldest_timestamp = timestamps[0].min(timestamps[1]).min(timestamps[2]);
    let newest_timestamp = timestamps[0].max(timestamps[1]).max(timestamps[2]);

    if report.min_price != min_price
        || report.max_price != max_price
        || report.median_price != median_price
        || report.oldest_timestamp != oldest_timestamp
        || report.newest_timestamp != newest_timestamp
    {
        return Err(ConsumerError::InvalidReport);
    }

    let expected_deviation = calculate_deviation_bps(min_price, max_price, median_price)
        .ok_or(ConsumerError::InvalidReport)?;
    if report.deviation_bps != expected_deviation {
        return Err(ConsumerError::InvalidReport);
    }

    Ok(())
}

fn median_if_safe(env: &Env, report: &GuardReport) -> Result<i128, ConsumerError> {
    // An explicit unsafe status is always a blocking result, even if the report
    // also contains malformed data.
    if report.status != GuardStatus::Safe {
        return Err(ConsumerError::UnsafePrice);
    }

    validate_report(env, report)?;

    let now = env.ledger().timestamp();
    if now.saturating_sub(report.oldest_timestamp) > MAX_AGE_SECONDS
        || report.newest_timestamp > now
        || report.deviation_bps > MAX_DEVIATION_BPS
    {
        return Err(ConsumerError::UnsafePrice);
    }

    Ok(report.median_price)
}

#[contract]
pub struct LendingGuard;

#[contractimpl]
impl LendingGuard {
    /// Return the pinned Testnet configuration so callers can verify it on-chain.
    pub fn config(env: Env) -> ConsumerConfig {
        pinned_config(&env)
    }

    /// Return the guarded median only when the pinned Price Guard reports a
    /// valid, fresh Safe report. A lending protocol can use this as a pre-trade
    /// or pre-liquidation check.
    pub fn safe_median(env: Env, price_guard: Address) -> Result<i128, ConsumerError> {
        validate_price_guard(&env, &price_guard)?;
        let client = PriceGuardClient::new(&env, &price_guard);
        let report = client.guard_btc();
        median_if_safe(&env, &report)
    }

    /// Return the guarded median using the explicitly pinned Testnet oracle
    /// contracts. Any substituted guard or oracle address is rejected before
    /// the external call.
    pub fn safe_median_with_oracles(
        env: Env,
        price_guard: Address,
        reflector: Address,
        chainlink: Address,
        redstone: Address,
    ) -> Result<i128, ConsumerError> {
        validate_price_guard(&env, &price_guard)?;
        validate_oracles(&env, &reflector, &chainlink, &redstone)?;
        let client = PriceGuardClient::new(&env, &price_guard);
        let report = client.guard_btc_with_oracles(&reflector, &chainlink, &redstone);
        median_if_safe(&env, &report)
    }
}

mod test;
