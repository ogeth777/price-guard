#![no_std]

use soroban_sdk::{
    contract, contractclient, contracterror, contractimpl, contracttype, Address, Env, Symbol, Vec,
};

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
}

fn median_if_safe(report: &GuardReport) -> Result<i128, ConsumerError> {
    if report.status == GuardStatus::Safe {
        Ok(report.median_price)
    } else {
        Err(ConsumerError::UnsafePrice)
    }
}

#[contract]
pub struct LendingGuard;

#[contractimpl]
impl LendingGuard {
    /// Return the guarded median only when Price Guard reports Safe.
    /// A lending protocol can use this as a pre-trade or pre-liquidation check.
    pub fn safe_median(env: Env, price_guard: Address) -> Result<i128, ConsumerError> {
        let client = PriceGuardClient::new(&env, &price_guard);
        let report = client.guard_btc();
        median_if_safe(&report)
    }

    /// Return the guarded median using explicitly configured oracle contracts.
    /// This allows the same consumer to be used with another Price Guard
    /// deployment without changing the aggregation logic.
    pub fn safe_median_with_oracles(
        env: Env,
        price_guard: Address,
        reflector: Address,
        chainlink: Address,
        redstone: Address,
    ) -> Result<i128, ConsumerError> {
        let client = PriceGuardClient::new(&env, &price_guard);
        let report = client.guard_btc_with_oracles(&reflector, &chainlink, &redstone);
        median_if_safe(&report)
    }
}

mod test;
