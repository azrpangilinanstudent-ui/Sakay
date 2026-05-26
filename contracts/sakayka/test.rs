#![cfg(test)]
use super::*;
use soroban_sdk::{testutils::Address as _, token, Address, Env};

/// Standard test environment setup recreating accounts, mock asset tokens, and SakayKa contract
fn setup_ph_test_env(env: &Env) -> (Address, Address, Address, token::Client<'static>, SakayKaContractClient<'static>) {
    let passenger = Address::generate(env);
    let driver = Address::generate(env);
    
    // Deploy token contract simulating local PHP Stablecoin (e.g., PHPC)
    let token_admin = Address::generate(env);
    let contract_token_id = env.register_stellar_asset_contract(token_admin.clone());
    let token_client = token::Client::new(env, &contract_token_id);
    
    // Deploy and register SakayKa contract instance
    let contract_id = env.register_contract(None, SakayKaContract);
    let contract_client = SakayKaContractClient::new(env, &contract_id);
    
    // Admin mints ₱200 worth of stablecoin tokens into passenger's account
    env.mock_all_auths();
    let token_admin_client = token::StellarAssetClient::new(env, &contract_token_id);
    token_admin_client.mint(&passenger, &200);

    (passenger, driver, contract_token_id, token_client, contract_client)
}

#[test]
fn test_happy_path_jeepney_commute() {
    let env = Env::default();
    env.mock_all_auths();
    let (passenger, driver, asset, token_client, contract) = setup_ph_test_env(&env);

    // Passenger boards jeepney: maximum endpoint fare is ₱35. Initial balance ₱200 -> ₱165
    contract.boarding_tap(&passenger, &driver, &asset, &35);
    assert_eq!(token_client.balance(&passenger), 165); 
    
    // Passenger drops off after a short distance (Minimum fare ₱15). Expected change back: ₱20
    contract.alighting_tap(&15);

    // Driver gets paid ₱15, commuter gets ₱20 change back. Balance: 165 + 20 = ₱185
    assert_eq!(token_client.balance(&driver), 15);
    assert_eq!(token_client.balance(&passenger), 185);
    assert_eq!(token_client.balance(&contract.address), 0);
}

#[test]
#[should_panic(expected = "Passenger ride already active")]
fn test_edge_case_prevent_double_boarding_scans() {
    let env = Env::default();
    env.mock_all_auths();
    let (passenger, driver, asset, _, contract) = setup_ph_test_env(&env);

    contract.boarding_tap(&passenger, &driver, &asset, &35);
    // Scanning again without finishing current journey triggers panic sequence
    contract.boarding_tap(&passenger, &driver, &asset, &35);
}

#[test]
fn test_state_verification_flow_lifecycle() {
    let env = Env::default();
    env.mock_all_auths();
    let (passenger, driver, asset, _, contract) = setup_ph_test_env(&env);

    assert_eq!(contract.is_ride_active(), false);
    contract.boarding_tap(&passenger, &driver, &asset, &35);
    assert_eq!(contract.is_ride_active(), true);
    
    contract.alighting_tap(&15);
    assert_eq!(contract.is_ride_active(), false);
}

#[test]
#[should_panic(expected = "No active ride session found")]
fn test_edge_case_alight_without_boarding() {
    let env = Env::default();
    let (_, _, _, _, contract) = setup_ph_test_env(&env);

    // Cannot process payment checkout without verified tap-in reference keys
    contract.alighting_tap(&15);
}

#[test]
#[should_panic(expected = "Fare calculated exceeds locked capital balance")]
fn test_edge_case_calculated_fare_exceeds_deposit() {
    let env = Env::default();
    env.mock_all_auths();
    let (passenger, driver, asset, _, contract) = setup_ph_test_env(&env);

    contract.boarding_tap(&passenger, &driver, &asset, &35);
    // Panic if unexpected manual computing systems return an outcome higher than capped escrow
    contract.alighting_tap(&40);
}