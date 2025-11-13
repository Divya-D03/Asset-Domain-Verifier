#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, String, Address, symbol_short};

// Structure to store asset information from TOML verification
#[contracttype]
#[derive(Clone)]
pub struct AssetInfo {
    pub asset_code: String,
    pub issuer: Address,
    pub domain: String,
    pub is_verified: bool,
    pub verification_time: u64,
}

// Mapping asset code to its verification data
#[contracttype]
pub enum AssetBook {
    Asset(String)
}

// Counter for total verified assets
const VERIFIED_COUNT: Symbol = symbol_short!("V_COUNT");

// Structure to store verification statistics
#[contracttype]
#[derive(Clone)]
pub struct VerificationStats {
    pub total_verified: u64,
    pub total_pending: u64,
}

const STATS: Symbol = symbol_short!("STATS");

#[contract]
pub struct AssetDomainVerifier;

#[contractimpl]
impl AssetDomainVerifier {
    
    // Function to register and verify an asset with its domain TOML information
    pub fn verify_asset(
        env: Env, 
        asset_code: String, 
        issuer: Address, 
        domain: String
    ) -> bool {
        
        // Check if asset already exists
        let existing_asset = Self::get_asset_info(env.clone(), asset_code.clone());
        
        if existing_asset.is_verified {
            log!(&env, "Asset already verified: {}", asset_code);
            panic!("Asset already verified!");
        }
        
        let verification_time = env.ledger().timestamp();
        
        // Create new asset info
        let asset_info = AssetInfo {
            asset_code: asset_code.clone(),
            issuer: issuer.clone(),
            domain: domain.clone(),
            is_verified: true,
            verification_time,
        };
        
        // Store asset information
        env.storage().instance().set(
            &AssetBook::Asset(asset_code.clone()), 
            &asset_info
        );
        
        // Update statistics
        let mut stats = Self::get_verification_stats(env.clone());
        stats.total_verified += 1;
        env.storage().instance().set(&STATS, &stats);
        
        // Update verified count
        let mut count: u64 = env.storage().instance().get(&VERIFIED_COUNT).unwrap_or(0);
        count += 1;
        env.storage().instance().set(&VERIFIED_COUNT, &count);
        
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Asset verified: {} from domain: {}", asset_code, domain);
        true
    }
    
    // Function to retrieve asset information by asset code
    pub fn get_asset_info(env: Env, asset_code: String) -> AssetInfo {
        let key = AssetBook::Asset(asset_code.clone());
        
        env.storage().instance().get(&key).unwrap_or(AssetInfo {
            asset_code: String::from_str(&env, "NOT_FOUND"),
            issuer: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            domain: String::from_str(&env, "NOT_FOUND"),
            is_verified: false,
            verification_time: 0,
        })
    }
    
    // Function to get verification statistics
    pub fn get_verification_stats(env: Env) -> VerificationStats {
        env.storage().instance().get(&STATS).unwrap_or(VerificationStats {
            total_verified: 0,
            total_pending: 0,
        })
    }
    
    // Function to check if a specific asset is verified
    pub fn is_asset_verified(env: Env, asset_code: String) -> bool {
        let asset_info = Self::get_asset_info(env.clone(), asset_code.clone());
        
        if asset_info.is_verified {
            log!(&env, "Asset {} is verified", asset_code);
            return true;
        }
        
        log!(&env, "Asset {} is not verified", asset_code);
        false
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::Env;

    #[test]
    fn test_verify_asset() {
        let env = Env::default();
        let contract_id = env.register_contract(None, AssetDomainVerifier);
        let client = AssetDomainVerifierClient::new(&env, &contract_id);
        
        let asset_code = String::from_str(&env, "USDC");
        let issuer = Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF"));
        let domain = String::from_str(&env, "example.com");
        
        let result = client.verify_asset(&asset_code, &issuer, &domain);
        assert_eq!(result, true);
    }
}