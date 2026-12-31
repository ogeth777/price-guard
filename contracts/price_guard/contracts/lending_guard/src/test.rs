#![cfg(test)]

use super::*;
use soroban_sdk::{
    testutils::{Address as _, Ledger as _},
    vec, Address, Env, Symbol,
};

const NOW: u64 = 1_800_000_000;

fn test_env() -> Env {
    let env = Env::default();
    env.ledger().set_timestamp(NOW);
    env
}

fn report_with_timestamps(env: &Env, status: GuardStatus, timestamps: [u64; 3]) -> GuardReport {
    let now = env.ledger().timestamp();
    let quotes = vec![
        &env,
        PriceQuote {
            provider: Symbol::new(env, "Reflector"),
            price: 4_800_000_000,
            timestamp: timestamps[0],
            source_decimals: 14,
        },
        PriceQuote {
            provider: Symbol::new(env, "Chainlink"),
            price: 4_810_000_000,
            timestamp: timestamps[1],
            source_decimals: 18,
        },
        PriceQuote {
            provider: Symbol::new(env, "RedStone"),
            price: 4_790_000_000,
            timestamp: timestamps[2],
            source_decimals: 8,
        },
    ];
    let oldest_timestamp = timestamps[0].min(timestamps[1]).min(timestamps[2]);
    let newest_timestamp = timestamps[0].max(timestamps[1]).max(timestamps[2]);
    GuardReport {
        asset: Symbol::new(env, "BTC"),
        quotes,
        median_price: 4_800_000_000,
        min_price: 4_790_000_000,
        max_price: 4_810_000_000,
        deviation_bps: 41,
        max_deviation_bps: 100,
        oldest_timestamp,
        newest_timestamp,
        checked_at: now,
        max_age_seconds: 7_200,
        status,
    }
}

fn report(env: &Env, status: GuardStatus) -> GuardReport {
    let now = env.ledger().timestamp();
    report_with_timestamps(env, status, [now - 60, now - 120, now - 180])
}

fn pinned_address(env: &Env, value: &str) -> Address {
    Address::from_str(env, value)
}

fn register_safe_guard(env: &Env) -> Address {
    let address = pinned_address(env, PRICE_GUARD_TESTNET);
    env.register_at(&address, MockSafePriceGuard, ());
    address
}

fn register_unsafe_guard(env: &Env) -> Address {
    let address = pinned_address(env, PRICE_GUARD_TESTNET);
    env.register_at(&address, MockUnsafePriceGuard, ());
    address
}

#[contract]
pub struct MockSafePriceGuard;

#[contractimpl]
impl MockSafePriceGuard {
    pub fn guard_btc(env: Env) -> GuardReport {
        report(&env, GuardStatus::Safe)
    }

    pub fn guard_btc_with_oracles(
        env: Env,
        reflector: Address,
        chainlink: Address,
        redstone: Address,
    ) -> GuardReport {
        let _ = (&reflector, &chainlink, &redstone);
        report(&env, GuardStatus::Safe)
    }
}

#[contract]
pub struct MockUnsafePriceGuard;

#[contractimpl]
impl MockUnsafePriceGuard {
    pub fn guard_btc(env: Env) -> GuardReport {
        report(&env, GuardStatus::Stale)
    }

    pub fn guard_btc_with_oracles(
        env: Env,
        reflector: Address,
        chainlink: Address,
        redstone: Address,
    ) -> GuardReport {
        let _ = (&reflector, &chainlink, &redstone);
        report(&env, GuardStatus::Stale)
    }
}

#[test]
fn returns_median_only_for_safe_report() {
    let env = test_env();
    let safe = report(&env, GuardStatus::Safe);
    assert_eq!(median_if_safe(&env, &safe), Ok(4_800_000_000));
}

#[test]
fn blocks_stale_dispersion_and_invalid_reports() {
    let env = test_env();
    for status in [
        GuardStatus::Stale,
        GuardStatus::Dispersion,
        GuardStatus::Invalid,
    ] {
        let unsafe_report = report(&env, status);
        assert_eq!(
            median_if_safe(&env, &unsafe_report),
            Err(ConsumerError::UnsafePrice)
        );
    }
}

#[test]
fn rejects_inconsistent_safe_report() {
    let env = test_env();
    let mut malformed = report(&env, GuardStatus::Safe);
    malformed.median_price += 1;
    assert_eq!(
        median_if_safe(&env, &malformed),
        Err(ConsumerError::InvalidReport)
    );
}

#[test]
fn rejects_stale_safe_report() {
    let env = test_env();
    let stale = report_with_timestamps(
        &env,
        GuardStatus::Safe,
        [NOW - 7_201, NOW - 7_201, NOW - 7_201],
    );
    assert_eq!(
        median_if_safe(&env, &stale),
        Err(ConsumerError::UnsafePrice)
    );
}

#[test]
fn rejects_non_pinned_report_thresholds() {
    let env = test_env();
    for (max_deviation_bps, max_age_seconds) in
        [(u32::MAX, 7_200), (100, u64::MAX), (1, 7_200), (100, 1)]
    {
        let mut malformed = report(&env, GuardStatus::Safe);
        malformed.max_deviation_bps = max_deviation_bps;
        malformed.max_age_seconds = max_age_seconds;
        assert_eq!(
            median_if_safe(&env, &malformed),
            Err(ConsumerError::InvalidReport)
        );
    }
}

#[test]
fn inflated_dispersion_threshold_cannot_bypass_guard() {
    let env = test_env();
    let now = env.ledger().timestamp();
    let mut malformed = report(&env, GuardStatus::Safe);
    malformed.quotes = vec![
        &env,
        PriceQuote {
            provider: Symbol::new(&env, "Reflector"),
            price: 4_800_000_000,
            timestamp: now - 60,
            source_decimals: 14,
        },
        PriceQuote {
            provider: Symbol::new(&env, "Chainlink"),
            price: 4_900_000_000,
            timestamp: now - 120,
            source_decimals: 18,
        },
        PriceQuote {
            provider: Symbol::new(&env, "RedStone"),
            price: 4_700_000_000,
            timestamp: now - 180,
            source_decimals: 8,
        },
    ];
    malformed.min_price = 4_700_000_000;
    malformed.max_price = 4_900_000_000;
    malformed.median_price = 4_800_000_000;
    malformed.deviation_bps = 416;
    malformed.max_deviation_bps = u32::MAX;

    assert_eq!(
        median_if_safe(&env, &malformed),
        Err(ConsumerError::InvalidReport)
    );
}

#[test]
fn inflated_freshness_threshold_cannot_bypass_guard() {
    let env = test_env();
    let mut malformed = report_with_timestamps(
        &env,
        GuardStatus::Safe,
        [NOW - 7_201, NOW - 7_201, NOW - 7_201],
    );
    malformed.max_age_seconds = u64::MAX;

    assert_eq!(
        median_if_safe(&env, &malformed),
        Err(ConsumerError::InvalidReport)
    );
}

#[test]
fn config_exposes_pinned_testnet_addresses() {
    let env = test_env();
    let lending_guard = env.register(LendingGuard, ());
    let client = LendingGuardClient::new(&env, &lending_guard);
    let config = client.config();

    assert_eq!(
        config.price_guard,
        pinned_address(&env, PRICE_GUARD_TESTNET)
    );
    assert_eq!(config.reflector, pinned_address(&env, REFLECTOR_TESTNET));
    assert_eq!(config.chainlink, pinned_address(&env, CHAINLINK_TESTNET));
    assert_eq!(config.redstone, pinned_address(&env, REDSTONE_TESTNET_BTC));
}

#[test]
fn safe_median_cross_contract_returns_median() {
    let env = test_env();
    let price_guard = register_safe_guard(&env);
    let lending_guard = env.register(LendingGuard, ());
    let client = LendingGuardClient::new(&env, &lending_guard);

    assert_eq!(client.safe_median(&price_guard), 4_800_000_000);
}

#[test]
fn safe_median_with_oracles_cross_contract_returns_median() {
    let env = test_env();
    let price_guard = register_safe_guard(&env);
    let lending_guard = env.register(LendingGuard, ());
    let client = LendingGuardClient::new(&env, &lending_guard);
    let reflector = pinned_address(&env, REFLECTOR_TESTNET);
    let chainlink = pinned_address(&env, CHAINLINK_TESTNET);
    let redstone = pinned_address(&env, REDSTONE_TESTNET_BTC);

    assert_eq!(
        client.safe_median_with_oracles(&price_guard, &reflector, &chainlink, &redstone,),
        4_800_000_000
    );
}

#[test]
fn safe_median_cross_contract_blocks_unsafe_report() {
    let env = test_env();
    let price_guard = register_unsafe_guard(&env);
    let lending_guard = env.register(LendingGuard, ());
    let client = LendingGuardClient::new(&env, &lending_guard);

    assert!(matches!(
        client.try_safe_median(&price_guard),
        Err(Ok(ConsumerError::UnsafePrice))
    ));
}

#[test]
fn safe_median_with_oracles_cross_contract_blocks_unsafe_report() {
    let env = test_env();
    let price_guard = register_unsafe_guard(&env);
    let lending_guard = env.register(LendingGuard, ());
    let client = LendingGuardClient::new(&env, &lending_guard);
    let reflector = pinned_address(&env, REFLECTOR_TESTNET);
    let chainlink = pinned_address(&env, CHAINLINK_TESTNET);
    let redstone = pinned_address(&env, REDSTONE_TESTNET_BTC);

    assert!(matches!(
        client.try_safe_median_with_oracles(&price_guard, &reflector, &chainlink, &redstone),
        Err(Ok(ConsumerError::UnsafePrice))
    ));
}

#[test]
fn rejects_an_unpinned_price_guard_before_calling_it() {
    let env = test_env();
    let price_guard = Address::generate(&env);
    env.register_at(&price_guard, MockSafePriceGuard, ());
    let lending_guard = env.register(LendingGuard, ());
    let client = LendingGuardClient::new(&env, &lending_guard);

    assert!(matches!(
        client.try_safe_median(&price_guard),
        Err(Ok(ConsumerError::InvalidAddress))
    ));
}

#[test]
fn rejects_each_unpinned_oracle_address() {
    let env = test_env();
    let price_guard = register_safe_guard(&env);
    let lending_guard = env.register(LendingGuard, ());
    let client = LendingGuardClient::new(&env, &lending_guard);
    let reflector = pinned_address(&env, REFLECTOR_TESTNET);
    let chainlink = pinned_address(&env, CHAINLINK_TESTNET);
    let redstone = pinned_address(&env, REDSTONE_TESTNET_BTC);
    let cases = [
        (Address::generate(&env), chainlink.clone(), redstone.clone()),
        (reflector.clone(), Address::generate(&env), redstone.clone()),
        (reflector, chainlink, Address::generate(&env)),
    ];

    for (reflector, chainlink, redstone) in cases {
        assert!(matches!(
            client.try_safe_median_with_oracles(&price_guard, &reflector, &chainlink, &redstone,),
            Err(Ok(ConsumerError::InvalidAddress))
        ));
    }
}

fn report_with_prices(env: &Env, prices: [i128; 3], deviation_bps: u32) -> GuardReport {
    let now = env.ledger().timestamp();
    let quotes = vec![
        &env,
        PriceQuote {
            provider: Symbol::new(env, "Reflector"),
            price: prices[0],
            timestamp: now - 60,
            source_decimals: 14,
        },
        PriceQuote {
            provider: Symbol::new(env, "Chainlink"),
            price: prices[1],
            timestamp: now - 120,
            source_decimals: 18,
        },
        PriceQuote {
            provider: Symbol::new(env, "RedStone"),
            price: prices[2],
            timestamp: now - 180,
            source_decimals: 8,
        },
    ];
    GuardReport {
        asset: Symbol::new(env, "BTC"),
        quotes,
        median_price: median3(prices[0], prices[1], prices[2]),
        min_price: prices[0].min(prices[1]).min(prices[2]),
        max_price: prices[0].max(prices[1]).max(prices[2]),
        deviation_bps,
        max_deviation_bps: 100,
        oldest_timestamp: now - 180,
        newest_timestamp: now - 60,
        checked_at: now,
        max_age_seconds: 7_200,
        status: GuardStatus::Safe,
    }
}

#[test]
fn accepts_deviation_threshold_boundary() {
    let env = test_env();
    let safe = report_with_prices(&env, [100, 100, 101], 100);
    assert_eq!(median_if_safe(&env, &safe), Ok(100));
}

#[test]
fn blocks_dispersion_above_threshold() {
    let env = test_env();
    let unsafe_report = report_with_prices(&env, [100, 100, 102], 200);
    assert_eq!(
        median_if_safe(&env, &unsafe_report),
        Err(ConsumerError::UnsafePrice)
    );
}

#[test]
fn accepts_exact_freshness_boundary() {
    let env = test_env();
    let safe = report_with_timestamps(
        &env,
        GuardStatus::Safe,
        [NOW - 7_200, NOW - 7_200, NOW - 7_200],
    );
    assert_eq!(median_if_safe(&env, &safe), Ok(4_800_000_000));
}

#[test]
fn rejects_future_quote_timestamp() {
    let env = test_env();
    let malformed = report_with_timestamps(&env, GuardStatus::Safe, [NOW + 1, NOW - 60, NOW - 120]);
    assert_eq!(
        median_if_safe(&env, &malformed),
        Err(ConsumerError::InvalidReport)
    );
}

#[test]
fn rejects_wrong_checked_at() {
    let env = test_env();
    let mut malformed = report(&env, GuardStatus::Safe);
    malformed.checked_at = NOW - 1;
    assert_eq!(
        median_if_safe(&env, &malformed),
        Err(ConsumerError::InvalidReport)
    );
}

#[test]
fn rejects_wrong_quote_count() {
    let env = test_env();
    let mut malformed = report(&env, GuardStatus::Safe);
    malformed.quotes = vec![
        &env,
        PriceQuote {
            provider: Symbol::new(&env, "Reflector"),
            price: 4_800_000_000,
            timestamp: NOW - 60,
            source_decimals: 14,
        },
    ];
    assert_eq!(
        median_if_safe(&env, &malformed),
        Err(ConsumerError::InvalidReport)
    );
}

#[test]
fn rejects_non_positive_quote() {
    let env = test_env();
    let malformed = report_with_prices(&env, [0, 100, 101], 100);
    assert_eq!(
        median_if_safe(&env, &malformed),
        Err(ConsumerError::InvalidReport)
    );
}

#[test]
fn rejects_wrong_asset() {
    let env = test_env();
    let mut malformed = report(&env, GuardStatus::Safe);
    malformed.asset = Symbol::new(&env, "ETH");
    assert_eq!(
        median_if_safe(&env, &malformed),
        Err(ConsumerError::InvalidReport)
    );
}

#[test]
fn rejects_inconsistent_aggregation_fields() {
    let env = test_env();

    let mut wrong_min = report(&env, GuardStatus::Safe);
    wrong_min.min_price += 1;
    assert_eq!(
        median_if_safe(&env, &wrong_min),
        Err(ConsumerError::InvalidReport)
    );

    let mut wrong_max = report(&env, GuardStatus::Safe);
    wrong_max.max_price -= 1;
    assert_eq!(
        median_if_safe(&env, &wrong_max),
        Err(ConsumerError::InvalidReport)
    );

    let mut wrong_deviation = report(&env, GuardStatus::Safe);
    wrong_deviation.deviation_bps += 1;
    assert_eq!(
        median_if_safe(&env, &wrong_deviation),
        Err(ConsumerError::InvalidReport)
    );

    let mut wrong_oldest = report(&env, GuardStatus::Safe);
    wrong_oldest.oldest_timestamp += 1;
    assert_eq!(
        median_if_safe(&env, &wrong_oldest),
        Err(ConsumerError::InvalidReport)
    );

    let mut wrong_newest = report(&env, GuardStatus::Safe);
    wrong_newest.newest_timestamp -= 1;
    assert_eq!(
        median_if_safe(&env, &wrong_newest),
        Err(ConsumerError::InvalidReport)
    );
}

#[test]
fn deviation_arithmetic_rejects_invalid_ranges() {
    assert_eq!(calculate_deviation_bps(0, 100, 100), None);
    assert_eq!(calculate_deviation_bps(101, 100, 100), None);
    assert_eq!(calculate_deviation_bps(100, 101, 0), None);
    assert_eq!(calculate_deviation_bps(100, 101, 100), Some(100));
    assert_eq!(calculate_deviation_bps(100, 102, 100), Some(200));
}
