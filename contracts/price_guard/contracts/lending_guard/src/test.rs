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

fn report(env: &Env, status: GuardStatus) -> GuardReport {
    let now = env.ledger().timestamp();
    let quotes = vec![
        &env,
        PriceQuote {
            provider: Symbol::new(env, "Reflector"),
            price: 4_800_000_000,
            timestamp: now - 60,
            source_decimals: 14,
        },
        PriceQuote {
            provider: Symbol::new(env, "Chainlink"),
            price: 4_810_000_000,
            timestamp: now - 120,
            source_decimals: 18,
        },
        PriceQuote {
            provider: Symbol::new(env, "RedStone"),
            price: 4_790_000_000,
            timestamp: now - 180,
            source_decimals: 8,
        },
    ];
    GuardReport {
        asset: Symbol::new(env, "BTC"),
        quotes,
        median_price: 4_800_000_000,
        min_price: 4_790_000_000,
        max_price: 4_810_000_000,
        deviation_bps: 41,
        max_deviation_bps: 100,
        oldest_timestamp: now - 180,
        newest_timestamp: now - 60,
        checked_at: now,
        max_age_seconds: 7_200,
        status,
    }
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
    let mut stale = report(&env, GuardStatus::Safe);
    stale.max_age_seconds = 1;
    assert_eq!(
        median_if_safe(&env, &stale),
        Err(ConsumerError::UnsafePrice)
    );
}

#[test]
fn safe_median_cross_contract_returns_median() {
    let env = test_env();
    let price_guard = env.register(MockSafePriceGuard, ());
    let lending_guard = env.register(LendingGuard, ());
    let client = LendingGuardClient::new(&env, &lending_guard);

    assert_eq!(client.safe_median(&price_guard), 4_800_000_000);
}

#[test]
fn safe_median_with_oracles_cross_contract_returns_median() {
    let env = test_env();
    let price_guard = env.register(MockSafePriceGuard, ());
    let lending_guard = env.register(LendingGuard, ());
    let client = LendingGuardClient::new(&env, &lending_guard);
    let reflector = Address::generate(&env);
    let chainlink = Address::generate(&env);
    let redstone = Address::generate(&env);

    assert_eq!(
        client.safe_median_with_oracles(&price_guard, &reflector, &chainlink, &redstone,),
        4_800_000_000
    );
}

#[test]
fn safe_median_cross_contract_blocks_unsafe_report() {
    let env = test_env();
    let price_guard = env.register(MockUnsafePriceGuard, ());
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
    let price_guard = env.register(MockUnsafePriceGuard, ());
    let lending_guard = env.register(LendingGuard, ());
    let client = LendingGuardClient::new(&env, &lending_guard);
    let reflector = Address::generate(&env);
    let chainlink = Address::generate(&env);
    let redstone = Address::generate(&env);

    assert!(matches!(
        client.try_safe_median_with_oracles(&price_guard, &reflector, &chainlink, &redstone),
        Err(Ok(ConsumerError::UnsafePrice))
    ));
}
