#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env, Symbol};

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DataKey {
    Passenger,
    Driver,
    Asset,
    LockedBaseAmount,
    IsRideActive,
}

#[contract]
pub struct SakayKaContract;

#[contractimpl]
impl SakayKaContract {
    /// Commuter scans QR code to board the jeepney, locking maximum fare route deposit
    pub fn boarding_tap(env: Env, passenger: Address, driver: Address, asset: Address, max_route_fare: i128) {
        passenger.require_auth();

        if env.storage().instance().has(&DataKey::IsRideActive) && 
           env.storage().instance().get(&DataKey::IsRideActive).unwrap_or(false) {
            panic!("Passenger ride already active");
        }

        let asset_client = token::Client::new(&env, &asset);
        
        // Transfer max route fare (e.g. 35 units representing ₱35) from passenger to contract escrow
        asset_client.transfer(&passenger, &env.current_contract_address(), &max_route_fare);

        env.storage().instance().set(&DataKey::Passenger, &passenger);
        env.storage().instance().set(&DataKey::Driver, &driver);
        env.storage().instance().set(&DataKey::Asset, &asset);
        env.storage().instance().set(&DataKey::LockedBaseAmount, &max_route_fare);
        env.storage().instance().set(&DataKey::IsRideActive, &true);

        env.events().publish(
            (Symbol::new(&env, "boarded"), passenger),
            max_route_fare,
        );
    }

    /// Passenger taps out upon exit. The contract retains actual distance fare and sends change back.
    pub fn alighting_tap(env: Env, final_calculated_fare: i128) {
        let is_active: bool = env.storage().instance().get(&DataKey::IsRideActive).unwrap_or(false);
        if !is_active {
            panic!("No active ride session found");
        }

        let passenger: Address = env.storage().instance().get(&DataKey::Passenger).unwrap();
        let driver: Address = env.storage().instance().get(&DataKey::Driver).unwrap();
        let asset_client = token::Client::new(&env, &env.storage().instance().get(&DataKey::Asset).unwrap());
        let locked_amount: i128 = env.storage().instance().get(&DataKey::LockedBaseAmount).unwrap();

        if final_calculated_fare > locked_amount {
            panic!("Fare calculated exceeds locked capital balance");
        }

        // Send actual fare earned directly to the Jeepney driver
        asset_client.transfer(&env.current_contract_address(), &driver, &final_calculated_fare);

        // Refund the loose change back to the passenger's mobile e-wallet
        let loose_change_refund = locked_amount - final_calculated_fare;
        if loose_change_refund > 0 {
            asset_client.transfer(&env.current_contract_address(), &passenger, &loose_change_refund);
        }

        // Close ride execution loop
        env.storage().instance().set(&DataKey::IsRideActive, &false);

        env.events().publish(
            (Symbol::new(&env, "alighted"), passenger),
            final_calculated_fare,
        );
    }

    /// View helper to cross-reference passenger current status
    pub fn is_ride_active(env: Env) -> bool {
        env.storage().instance().get(&DataKey::IsRideActive).unwrap_or(false)
    }
}

#[cfg(test)]
mod tests;