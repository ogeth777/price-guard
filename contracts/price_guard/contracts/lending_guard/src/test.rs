#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env, Symbol};

fn report(env: &Env, status: GuardStatus) -> GuardReport {
    GuardReport {
        asset: Symbol::new(env, "BTC"),
        quotes: Vec::new(env),
        median_price: 4_800_000_000,
        min_price: 4_790_000_000,
        max_price: 4_810_000_000,
        deviation_bps: 41,
        max_deviation_bps: 100,
        oldest_timestamp: 100,
        newest_timestamp: 100,
        checked_at: 100,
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
    let env = Env::default();
    let safe = report(&env, GuardStatus::Safe);
    assert_eq!(median_if_safe(&safe), Ok(4_800_000_000));
}

#[test]
fn blocks_stale_dispersion_and_invalid_reports() {
    let env = Env::default();
    for status in [
        GuardStatus::Stale,
        GuardStatus::Dispersion,
        GuardStatus::Invalid,
    ] {
        let unsafe_report = report(&env, status);
        assert_eq!(
            median_if_safe(&unsafe_report),
            Err(ConsumerError::UnsafePrice)
        );
    }
}

#[test]
fn safe_median_cross_contract_returns_median() {
    let env = Env::default();
    let price_guard = env.register(MockSafePriceGuard, ());
    let lending_guard = env.register(LendingGuard, ());
    let client = LendingGuardClient::new(&env, &lending_guard);

    assert_eq!(client.safe_median(&price_guard), 4_800_000_000);
}

#[test]
fn safe_median_with_oracles_cross_contract_returns_median() {
    let env = Env::default();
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
    let env = Env::default();
    let price_guard = env.register(MockUnsafePriceGuard, ());
    let lending_guard = env.register(LendingGuard, ());
    let client = LendingGuardClient::new(&env, &lending_guard);

    assert!(matches!(
        client.try_safe_median(&price_guard),
        Err(Err(ConsumerError::UnsafePrice))
    ));
}

#[test]
fn safe_median_with_oracles_cross_contract_blocks_unsafe_report() {
    let env = Env::default();
    let price_guard = env.register(MockUnsafePriceGuard, ());
    let lending_guard = env.register(LendingGuard, ());
    let client = LendingGuardClient::new(&env, &lending_guard);
    let reflector = Address::generate(&env);
    let chainlink = Address::generate(&env);
    let redstone = Address::generate(&env);

    assert!(matches!(
        client.try_safe_median_with_oracles(&price_guard, &reflector, &chainlink, &redstone),
        Err(Err(ConsumerError::UnsafePrice))
    ));
}
