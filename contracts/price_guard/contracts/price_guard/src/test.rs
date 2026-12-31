#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, vec, Address, Env, Symbol};

fn quote(env: &Env, provider: &str, price: i128, timestamp: u64) -> PriceQuote {
    PriceQuote {
        provider: Symbol::new(env, provider),
        price,
        timestamp,
        source_decimals: OUTPUT_DECIMALS,
    }
}

#[test]
fn median_handles_all_permutations_and_duplicates() {
    for (a, b, c) in [
        (1i128, 2, 3),
        (1, 3, 2),
        (2, 1, 3),
        (2, 3, 1),
        (3, 1, 2),
        (3, 2, 1),
    ] {
        assert_eq!(median3(a, b, c), 2);
    }

    for value in [1i128, 2, 3] {
        assert_eq!(median3(value, value, value), value);
    }
    assert_eq!(median3(2, 2, 1), 2);
    assert_eq!(median3(1, 1, 2), 1);
    assert_eq!(median3(2, 1, 1), 1);
}

#[test]
fn rescales_oracle_precisions_without_losing_integer_precision() {
    assert_eq!(
        rescale(4_802_915_955_923_434_081, 14, 8),
        Some(4_802_915_955_923)
    );
    assert_eq!(
        rescale(47_943_510_780_639_960_000_000, 18, 8),
        Some(4_794_351_078_063)
    );
    assert_eq!(rescale(4_812_664_000_000, 8, 8), Some(4_812_664_000_000));
    assert_eq!(rescale(12, 2, 4), Some(1_200));
}

#[test]
fn accepts_fresh_aligned_prices() {
    let env = Env::default();
    let now = 1_800_000_000;
    let quotes = vec![
        &env,
        quote(&env, "Reflector", 4_800_000_000, now - 60),
        quote(&env, "Chainlink", 4_810_000_000, now - 120),
        quote(&env, "RedStone", 4_790_000_000, now - 180),
    ];

    let report = evaluate_quotes(&env, quotes, now, 100, 7_200);
    assert_eq!(report.status, GuardStatus::Safe);
    assert_eq!(report.median_price, 4_800_000_000);
    assert_eq!(report.min_price, 4_790_000_000);
    assert_eq!(report.max_price, 4_810_000_000);
    assert_eq!(report.deviation_bps, 41);
}

#[test]
fn rejects_stale_prices() {
    let env = Env::default();
    let now = 1_800_000_000;
    let quotes = vec![
        &env,
        quote(&env, "Reflector", 4_800_000_000, now - 60),
        quote(&env, "Chainlink", 4_800_000_000, now - 7_201),
        quote(&env, "RedStone", 4_800_000_000, now - 120),
    ];

    let report = evaluate_quotes(&env, quotes, now, 100, 7_200);
    assert_eq!(report.status, GuardStatus::Stale);
}

#[test]
fn rejects_excessive_price_dispersion() {
    let env = Env::default();
    let now = 1_800_000_000;
    let quotes = vec![
        &env,
        quote(&env, "Reflector", 4_800_000_000, now - 60),
        quote(&env, "Chainlink", 4_900_000_000, now - 120),
        quote(&env, "RedStone", 4_700_000_000, now - 180),
    ];

    let report = evaluate_quotes(&env, quotes, now, 100, 7_200);
    assert_eq!(report.status, GuardStatus::Dispersion);
    assert!(report.deviation_bps > 100);
}

#[test]
fn rejects_non_positive_prices() {
    let env = Env::default();
    let now = 1_800_000_000;
    let quotes = vec![
        &env,
        quote(&env, "Reflector", 0, now - 60),
        quote(&env, "Chainlink", 4_800_000_000, now - 120),
        quote(&env, "RedStone", 4_800_000_000, now - 180),
    ];

    let report = evaluate_quotes(&env, quotes, now, 100, 7_200);
    assert_eq!(report.status, GuardStatus::Invalid);
}

#[test]
fn config_exposes_pinned_oracle_configuration() {
    let env = Env::default();
    let config = pinned_oracle_config(&env);

    assert_eq!(config.reflector, Address::from_str(&env, REFLECTOR_TESTNET));
    assert_eq!(config.chainlink, Address::from_str(&env, CHAINLINK_TESTNET));
    assert_eq!(
        config.redstone,
        Address::from_str(&env, REDSTONE_TESTNET_BTC)
    );
    assert_eq!(config.output_decimals, OUTPUT_DECIMALS);
    assert_eq!(config.max_deviation_bps, MAX_DEVIATION_BPS);
    assert_eq!(config.max_age_seconds, MAX_AGE_SECONDS);
}

#[test]
fn validates_pinned_oracle_addresses_and_rejects_substitutions() {
    let env = Env::default();
    let reflector = Address::from_str(&env, REFLECTOR_TESTNET);
    let chainlink = Address::from_str(&env, CHAINLINK_TESTNET);
    let redstone = Address::from_str(&env, REDSTONE_TESTNET_BTC);
    assert_eq!(
        validate_oracle_addresses(&env, &reflector, &chainlink, &redstone),
        Ok(())
    );

    let cases = [
        (Address::generate(&env), chainlink.clone(), redstone.clone()),
        (reflector.clone(), Address::generate(&env), redstone.clone()),
        (reflector, chainlink, Address::generate(&env)),
    ];
    for (reflector, chainlink, redstone) in cases {
        assert_eq!(
            validate_oracle_addresses(&env, &reflector, &chainlink, &redstone),
            Err(GuardError::InvalidOracle)
        );
    }
}

#[test]
fn median_handles_negative_and_extreme_values() {
    assert_eq!(median3(-3, -1, -2), -2);
    assert_eq!(median3(i128::MIN, 0, i128::MAX), 0);
    assert_eq!(
        median3(i128::MAX, i128::MAX - 1, i128::MAX - 2),
        i128::MAX - 1
    );
}

#[test]
fn rescales_with_checked_overflow_errors() {
    assert_eq!(rescale(i128::MAX, 0, 1), None);
    assert_eq!(rescale(1, u32::MAX, 0), None);
}

#[test]
fn accepts_deviation_threshold_boundary() {
    let env = Env::default();
    let now = 1_800_000_000;
    let quotes = vec![
        &env,
        quote(&env, "Reflector", 100, now - 60),
        quote(&env, "Chainlink", 100, now - 120),
        quote(&env, "RedStone", 101, now - 180),
    ];

    let report = evaluate_quotes(&env, quotes, now, 100, 7_200);
    assert_eq!(report.status, GuardStatus::Safe);
    assert_eq!(report.deviation_bps, 100);
}

#[test]
fn rejects_dispersion_above_threshold() {
    let env = Env::default();
    let now = 1_800_000_000;
    let quotes = vec![
        &env,
        quote(&env, "Reflector", 100, now - 60),
        quote(&env, "Chainlink", 100, now - 120),
        quote(&env, "RedStone", 102, now - 180),
    ];

    let report = evaluate_quotes(&env, quotes, now, 100, 7_200);
    assert_eq!(report.status, GuardStatus::Dispersion);
    assert_eq!(report.deviation_bps, 200);
}

#[test]
fn accepts_exact_freshness_boundary() {
    let env = Env::default();
    let now = 1_800_000_000;
    let quotes = vec![
        &env,
        quote(&env, "Reflector", 100, now - 7_200),
        quote(&env, "Chainlink", 100, now - 7_200),
        quote(&env, "RedStone", 100, now - 7_200),
    ];

    let report = evaluate_quotes(&env, quotes, now, 100, 7_200);
    assert_eq!(report.status, GuardStatus::Safe);
}

#[test]
fn rejects_zero_and_future_timestamps() {
    let env = Env::default();
    let now = 1_800_000_000;
    let zero_timestamp = vec![
        &env,
        quote(&env, "Reflector", 100, 0),
        quote(&env, "Chainlink", 100, now - 60),
        quote(&env, "RedStone", 100, now - 120),
    ];
    assert_eq!(
        evaluate_quotes(&env, zero_timestamp, now, 100, 7_200).status,
        GuardStatus::Invalid
    );

    let future_timestamp = vec![
        &env,
        quote(&env, "Reflector", 100, now + 1),
        quote(&env, "Chainlink", 100, now - 60),
        quote(&env, "RedStone", 100, now - 120),
    ];
    assert_eq!(
        evaluate_quotes(&env, future_timestamp, now, 100, 7_200).status,
        GuardStatus::Stale
    );
}
