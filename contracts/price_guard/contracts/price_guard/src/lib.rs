#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, panic_with_error, vec, Address, BytesN,
    Env, Symbol, Vec,
};

mod oracle;
mod test;

use oracle::chainlink::ChainlinkClient;
use oracle::redstone::RedStoneClient;
use oracle::reflector::{Asset as ReflectorAsset, ReflectorClient};

const REFLECTOR_TESTNET: &str = "CCYOZJCOPG34LLQQ7N24YXBM7LL62R7ONMZ3G6WZAAYPB5OYKOMJRN63";
const CHAINLINK_TESTNET: &str = "CBUF6IADAWPWIDWRTHJNINKXHG2UTIQ6TU2F2HRAXWAI7OT3KJPKK6O4";
const REDSTONE_TESTNET_BTC: &str = "CA4ANRUJLWRNEY6JT46LP2O7YM2R7HJWYWWIQUPW3WQEYXTV7GHIPC3L";

// Chainlink BTC/USD Feed ID, without the 0x prefix used on the docs website.
const CHAINLINK_BTC_USD_DATA_ID: [u8; 32] = [
    0x01, 0xa0, 0xb4, 0xd9, 0x20, 0x00, 0x03, 0x32, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];

const OUTPUT_DECIMALS: u32 = 8;
const MAX_DEVIATION_BPS: u32 = 100; // 1%
const MAX_AGE_SECONDS: u64 = 7_200; // 2 hours; testnet feeds have longer heartbeats.

#[contract]
pub struct Contract;

#[contracttype]
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct PriceQuote {
    pub provider: Symbol,
    /// Price normalized to OUTPUT_DECIMALS (8 decimal places).
    pub price: i128,
    /// Unix timestamp in seconds.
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
    /// (max - min) / median, expressed in basis points.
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
pub struct OracleConfig {
    pub reflector: Address,
    pub chainlink: Address,
    pub redstone: Address,
    pub output_decimals: u32,
    pub max_deviation_bps: u32,
    pub max_age_seconds: u64,
}

#[contracterror]
#[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
#[repr(u32)]
pub enum GuardError {
    MissingPrice = 1,
    InvalidQuoteCount = 2,
    NumericOverflow = 3,
    InvalidOracle = 4,
}

fn pinned_oracle_config(env: &Env) -> OracleConfig {
    OracleConfig {
        reflector: Address::from_str(env, REFLECTOR_TESTNET),
        chainlink: Address::from_str(env, CHAINLINK_TESTNET),
        redstone: Address::from_str(env, REDSTONE_TESTNET_BTC),
        output_decimals: OUTPUT_DECIMALS,
        max_deviation_bps: MAX_DEVIATION_BPS,
        max_age_seconds: MAX_AGE_SECONDS,
    }
}

fn validate_oracle_addresses(
    env: &Env,
    reflector: &Address,
    chainlink: &Address,
    redstone: &Address,
) -> Result<(), GuardError> {
    let expected = pinned_oracle_config(env);
    if reflector == &expected.reflector
        && chainlink == &expected.chainlink
        && redstone == &expected.redstone
    {
        Ok(())
    } else {
        Err(GuardError::InvalidOracle)
    }
}

#[contractimpl]
impl Contract {
    /// Return the pinned Testnet oracle and risk configuration.
    pub fn config(env: Env) -> OracleConfig {
        pinned_oracle_config(&env)
    }

    /// Guard BTC/USD using the public Testnet oracle deployments.
    ///
    /// This is a read-only function: callers simulate it and do not need to sign
    /// or submit a transaction. Prices are read directly from the oracle contracts.
    pub fn guard_btc(env: Env) -> GuardReport {
        let reflector = Address::from_str(&env, REFLECTOR_TESTNET);
        let chainlink = Address::from_str(&env, CHAINLINK_TESTNET);
        let redstone = Address::from_str(&env, REDSTONE_TESTNET_BTC);
        Self::guard_btc_with_oracles(env, reflector, chainlink, redstone)
    }

    /// Same guard with the explicitly pinned Testnet oracle addresses.
    /// Substituted addresses are rejected before any oracle call. A different
    /// network or protocol configuration requires a new reviewed deployment.
    pub fn guard_btc_with_oracles(
        env: Env,
        reflector: Address,
        chainlink: Address,
        redstone: Address,
    ) -> GuardReport {
        validate_oracle_addresses(&env, &reflector, &chainlink, &redstone).unwrap_or_else(
            |error| {
                panic_with_error!(&env, error);
            },
        );
        let btc = Symbol::new(&env, "BTC");
        let reflector_asset = ReflectorAsset::Other(btc);

        let reflector_client = ReflectorClient::new(&env, &reflector);
        let reflector_data = reflector_client
            .lastprice(&reflector_asset)
            .unwrap_or_else(|| {
                panic_with_error!(&env, GuardError::MissingPrice);
            });
        let reflector_decimals = reflector_client.decimals();
        let reflector_price = rescale(reflector_data.price, reflector_decimals, OUTPUT_DECIMALS)
            .unwrap_or_else(|| panic_with_error!(&env, GuardError::NumericOverflow));

        let chainlink_client = ChainlinkClient::new(&env, &chainlink);
        let data_id = BytesN::from_array(&env, &CHAINLINK_BTC_USD_DATA_ID);
        // Read the feed's precision instead of assuming that every Chainlink
        // deployment uses the same number of decimals.
        let chainlink_decimals = chainlink_client.decimals(&data_id);
        let chainlink_round = chainlink_client.latest_round(&data_id, &chainlink_decimals);
        let chainlink_raw = chainlink_round
            .answer
            .to_i128()
            .unwrap_or_else(|| panic_with_error!(&env, GuardError::NumericOverflow));
        let chainlink_price = rescale(chainlink_raw, chainlink_decimals, OUTPUT_DECIMALS)
            .unwrap_or_else(|| panic_with_error!(&env, GuardError::NumericOverflow));

        let redstone_client = RedStoneClient::new(&env, &redstone);
        let redstone_data = redstone_client.read_price_data();
        let redstone_decimals_u64 = redstone_client.decimals();
        if redstone_decimals_u64 > u32::MAX as u64 {
            panic_with_error!(&env, GuardError::NumericOverflow);
        }
        let redstone_decimals = redstone_decimals_u64 as u32;
        let redstone_raw_u128 = redstone_data
            .price
            .to_u128()
            .unwrap_or_else(|| panic_with_error!(&env, GuardError::NumericOverflow));
        if redstone_raw_u128 > i128::MAX as u128 {
            panic_with_error!(&env, GuardError::NumericOverflow);
        }
        let redstone_price = rescale(
            redstone_raw_u128 as i128,
            redstone_decimals,
            OUTPUT_DECIMALS,
        )
        .unwrap_or_else(|| panic_with_error!(&env, GuardError::NumericOverflow));

        let quotes = vec![
            &env,
            PriceQuote {
                provider: Symbol::new(&env, "Reflector"),
                price: reflector_price,
                timestamp: reflector_data.timestamp,
                source_decimals: reflector_decimals,
            },
            PriceQuote {
                provider: Symbol::new(&env, "Chainlink"),
                price: chainlink_price,
                timestamp: chainlink_round.timestamp,
                source_decimals: chainlink_decimals,
            },
            PriceQuote {
                provider: Symbol::new(&env, "RedStone"),
                price: redstone_price,
                // RedStone timestamps are milliseconds; the report uses seconds.
                timestamp: redstone_data.package_timestamp / 1_000,
                source_decimals: redstone_decimals,
            },
        ];

        evaluate_quotes(
            &env,
            quotes,
            env.ledger().timestamp(),
            MAX_DEVIATION_BPS,
            MAX_AGE_SECONDS,
        )
    }
}

/// Convert between decimal precisions with checked arithmetic.
fn rescale(value: i128, from_decimals: u32, to_decimals: u32) -> Option<i128> {
    if from_decimals == to_decimals {
        return Some(value);
    }

    let exponent = from_decimals.abs_diff(to_decimals);
    let mut factor = 1i128;
    for _ in 0..exponent {
        factor = factor.checked_mul(10)?;
    }

    if from_decimals > to_decimals {
        value.checked_div(factor)
    } else {
        value.checked_mul(factor)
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

fn evaluate_quotes(
    env: &Env,
    quotes: Vec<PriceQuote>,
    now: u64,
    max_deviation_bps: u32,
    max_age_seconds: u64,
) -> GuardReport {
    if quotes.len() != 3 {
        panic_with_error!(env, GuardError::InvalidQuoteCount);
    }

    let mut prices = [0i128; 3];
    let mut oldest_timestamp = u64::MAX;
    let mut newest_timestamp = 0u64;
    let mut invalid = false;
    let mut stale = false;

    for (index, quote) in quotes.iter().enumerate() {
        prices[index] = quote.price;
        oldest_timestamp = oldest_timestamp.min(quote.timestamp);
        newest_timestamp = newest_timestamp.max(quote.timestamp);

        if quote.price <= 0 || quote.timestamp == 0 {
            invalid = true;
        }
        if quote.timestamp > now || now.saturating_sub(quote.timestamp) > max_age_seconds {
            stale = true;
        }
    }

    let min_price = prices[0].min(prices[1]).min(prices[2]);
    let max_price = prices[0].max(prices[1]).max(prices[2]);
    let median_price = median3(prices[0], prices[1], prices[2]);

    let deviation_bps = if invalid || median_price <= 0 {
        0
    } else {
        let spread = (max_price - min_price) as u128;
        let median = median_price as u128;
        match spread.checked_mul(10_000) {
            Some(scaled) => (scaled / median).min(u32::MAX as u128) as u32,
            None => u32::MAX,
        }
    };

    let dispersion = deviation_bps > max_deviation_bps;
    let status = if invalid {
        GuardStatus::Invalid
    } else if stale {
        GuardStatus::Stale
    } else if dispersion {
        GuardStatus::Dispersion
    } else {
        GuardStatus::Safe
    };

    GuardReport {
        asset: Symbol::new(env, "BTC"),
        quotes,
        median_price,
        min_price,
        max_price,
        deviation_bps,
        max_deviation_bps,
        oldest_timestamp,
        newest_timestamp,
        checked_at: now,
        max_age_seconds,
        status,
    }
}
