#![cfg(test)]
//! Test for #605: `set_paused` prevents `register_alert` while paused.

use crate::*;
use soroban_sdk::{testutils::Address as _, vec, Address, Env, String};

fn setup() -> (Env, AlertRegistryClient<'static>, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(AlertRegistry, ());
    let client = AlertRegistryClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize(&admin);
    (env, client, admin)
}

fn hash64(env: &Env) -> String {
    String::from_str(env, "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
}

/// Pausing the contract causes `register_alert` to return `ContractPaused` (#605).
#[test]
fn test_set_paused_blocks_register_alert() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    let target = Address::generate(&env);
    let rules = vec![&env, String::from_str(&env, "rule:transfer")];

    client.set_paused(&admin, &true);
    assert!(client.is_paused());

    assert_eq!(
        client
            .try_register_alert(&owner, &target, &String::from_str(&env, "A"), &hash64(&env), &rules, &None)
            .unwrap_err()
            .unwrap(),
        ContractError::ContractPaused
    );

    // No alert should have been stored.
    assert_eq!(client.get_alert_count(), 0);
}
