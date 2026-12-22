//! Tests verifying that `remove_alert` cleans up both `OwnerIndex` and
//! `ContractIndex` entries (#606).
//!
//! After the only alert for a contract is removed,
//! `get_alerts_for_contract` must return an empty vec for that contract.

#![cfg(test)]

use soroban_sdk::{
    testutils::Address as _,
    vec, Address, Env, String,
};

use crate::{AlertRegistry, AlertRegistryClient};

const HASH: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn setup() -> (Env, AlertRegistryClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(AlertRegistry, ());
    let client = AlertRegistryClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize(&admin);
    (env, client)
}

/// Register one alert for contract C, remove it, then assert that
/// `get_alerts_for_contract(querier, C)` returns an empty vec.
#[test]
fn remove_alert_clears_contract_index() {
    let (env, client) = setup();
    let owner = Address::generate(&env);
    let contract_c = Address::generate(&env);
    let querier = Address::generate(&env);

    let id = client.register_alert(
        &owner,
        &contract_c,
        &String::from_str(&env, "my alert"),
        &String::from_str(&env, HASH),
        &vec![&env, String::from_str(&env, "rule:transfer")],
        &None,
    );

    // Sanity check: the alert is visible before removal.
    assert_eq!(
        client.get_alerts_for_contract(&querier, &contract_c).len(),
        1,
        "alert must appear in ContractIndex before removal"
    );

    client.remove_alert(&owner, &id);

    // After removal the ContractIndex must be empty.
    assert_eq!(
        client.get_alerts_for_contract(&querier, &contract_c).len(),
        0,
        "get_alerts_for_contract must return empty after the only alert is removed"
    );
}

/// Removing one of two alerts for a contract must leave the other in the index.
#[test]
fn remove_one_of_two_alerts_leaves_the_other() {
    let (env, client) = setup();
    let owner = Address::generate(&env);
    let contract_c = Address::generate(&env);
    let querier = Address::generate(&env);

    let id1 = client.register_alert(
        &owner,
        &contract_c,
        &String::from_str(&env, "alert 1"),
        &String::from_str(&env, HASH),
        &vec![&env, String::from_str(&env, "rule:transfer")],
        &None,
    );
    let _id2 = client.register_alert(
        &owner,
        &contract_c,
        &String::from_str(&env, "alert 2"),
        &String::from_str(&env, HASH),
        &vec![&env, String::from_str(&env, "rule:transfer")],
        &None,
    );

    client.remove_alert(&owner, &id1);

    assert_eq!(
        client.get_alerts_for_contract(&querier, &contract_c).len(),
        1,
        "one alert must remain in ContractIndex after the other is removed"
    );
}

/// After removal, the removed ID must not appear in `get_alerts_for_contract`
/// (no ghost IDs) and `contract_alert_count` must be decremented consistently.
#[test]
fn remove_alert_leaves_no_ghost_ids_and_decrements_count() {
    let (env, client) = setup();
    let owner = Address::generate(&env);
    let contract_c = Address::generate(&env);
    let querier = Address::generate(&env);

    let id1 = client.register_alert(
        &owner,
        &contract_c,
        &String::from_str(&env, "alert 1"),
        &String::from_str(&env, HASH),
        &vec![&env, String::from_str(&env, "rule:transfer")],
        &None,
    );
    let id2 = client.register_alert(
        &owner,
        &contract_c,
        &String::from_str(&env, "alert 2"),
        &String::from_str(&env, HASH),
        &vec![&env, String::from_str(&env, "rule:transfer")],
        &None,
    );

    assert_eq!(
        client.contract_alert_count(&contract_c),
        2,
        "count must reflect both registered alerts"
    );

    client.remove_alert(&owner, &id1);

    let remaining = client.get_alerts_for_contract(&querier, &contract_c);
    assert_eq!(
        remaining.len(),
        1,
        "exactly one alert must remain in ContractIndex"
    );
    assert!(
        !remaining.contains(&id1),
        "removed ID must not remain as a ghost in ContractIndex"
    );
    assert!(
        remaining.contains(&id2),
        "the remaining alert ID must be intact in ContractIndex"
    );
    assert_eq!(
        client.contract_alert_count(&contract_c),
        1,
        "contract_alert_count must be decremented after removal"
    );
}

/// Removing one of several alerts must leave all remaining IDs intact and
/// keep the count consistent with the number of indexed IDs.
#[test]
fn remove_one_of_several_alerts_keeps_remaining_ids_intact() {
    let (env, client) = setup();
    let owner = Address::generate(&env);
    let contract_c = Address::generate(&env);
    let querier = Address::generate(&env);

    let id1 = client.register_alert(
        &owner,
        &contract_c,
        &String::from_str(&env, "alert 1"),
        &String::from_str(&env, HASH),
        &vec![&env, String::from_str(&env, "rule:transfer")],
        &None,
    );
    let id2 = client.register_alert(
        &owner,
        &contract_c,
        &String::from_str(&env, "alert 2"),
        &String::from_str(&env, HASH),
        &vec![&env, String::from_str(&env, "rule:transfer")],
        &None,
    );
    let id3 = client.register_alert(
        &owner,
        &contract_c,
        &String::from_str(&env, "alert 3"),
        &String::from_str(&env, HASH),
        &vec![&env, String::from_str(&env, "rule:transfer")],
        &None,
    );

    client.remove_alert(&owner, &id2);

    let remaining = client.get_alerts_for_contract(&querier, &contract_c);
    assert_eq!(
        remaining.len(),
        2,
        "two alerts must remain in ContractIndex"
    );
    assert!(
        !remaining.contains(&id2),
        "removed ID must not remain as a ghost in ContractIndex"
    );
    assert!(
        remaining.contains(&id1),
        "first remaining alert ID must be intact"
    );
    assert!(
        remaining.contains(&id3),
        "second remaining alert ID must be intact"
    );
    assert_eq!(
        client.contract_alert_count(&contract_c),
        2,
        "contract_alert_count must match the number of remaining indexed IDs"
    );
}
