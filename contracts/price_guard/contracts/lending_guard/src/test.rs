#![cfg(test)]

use super::*;
use soroban_sdk::{Env, Symbol};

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
