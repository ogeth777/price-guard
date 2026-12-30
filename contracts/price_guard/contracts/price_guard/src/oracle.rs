#![allow(dead_code)]

//! Minimal on-chain interfaces for the oracle providers used by Price Guard.
//!
//! The type names and field layouts mirror the providers' public contract
//! specifications so cross-contract calls use the exact Soroban encoding.

pub mod reflector {
    use soroban_sdk::{contractclient, contracttype, Address, Symbol, Vec};

    #[contractclient(name = "ReflectorClient")]
    pub trait Contract {
        fn decimals() -> u32;
        fn lastprice(asset: Asset) -> Option<PriceData>;
        fn assets() -> Vec<Asset>;
        fn resolution() -> u32;
    }

    #[contracttype]
    #[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
    pub enum Asset {
        Stellar(Address),
        Other(Symbol),
    }

    #[contracttype]
    #[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
    pub struct PriceData {
        pub price: i128,
        pub timestamp: u64,
    }
}

pub mod chainlink {
    use soroban_sdk::{contractclient, contracterror, contracttype, BytesN, I256};

    #[contractclient(name = "ChainlinkClient")]
    pub trait Contract {
        fn latest_round(data_id: BytesN<32>, decimals: u32) -> Result<Round, ProxyReadError>;
        fn decimals(data_id: BytesN<32>) -> Result<u32, ProxyReadError>;
    }

    #[contracttype]
    #[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Round {
        pub round_id: u64,
        pub answer: I256,
        pub timestamp: u64,
    }

    #[contracterror]
    #[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[repr(u32)]
    pub enum ProxyReadError {
        NoDataPresent = 50,
        InvalidDecimals = 51,
        RoundsToZero = 52,
    }
}

pub mod redstone {
    use soroban_sdk::{contractclient, contracttype, Error, U256};

    #[contractclient(name = "RedStoneClient")]
    pub trait Contract {
        fn decimals() -> u64;
        fn read_price_data() -> Result<PriceData, Error>;
    }

    #[contracttype]
    #[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
    pub struct PriceData {
        pub package_timestamp: u64,
        pub price: U256,
        pub write_timestamp: u64,
    }
}
