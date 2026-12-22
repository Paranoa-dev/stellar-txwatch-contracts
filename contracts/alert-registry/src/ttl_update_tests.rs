//! TTL is extended on every `update_alert` call (#621).
//!
//! After advancing the ledger by half of `DEFAULT_TTL`, calling `update_alert`
//! must bump the alert's TTL so it remains readable afterwards.

#![cfg(test)]

use soroban_sdk::{testutils::{Address as _, Ledger as _}, vec, Address, Env, String};

use crate::{AlertRegistry, AlertRegistryClient, DEFAULT_TTL, MAX_TTL};

fn setup() -> (Env, AlertRegistryClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(AlertRegistry, ());
    (env.clone(), AlertRegistryClient::new(&env, &contract_id))
}

/// Register an alert, advance the ledger by half of `DEFAULT_TTL`, call
/// `update_alert`, then assert the alert is still readable.
///
/// Without the TTL extension inside `update_alert` the entry would expire at
/// `DEFAULT_TTL` ledgers from the initial write, so an advance of
/// `DEFAULT_TTL / 2 + 1` after the update (totalling more than `DEFAULT_TTL`
/// from registration) would make it absent. With the bump it must still be
/// `Some`.
#[test]
fn update_alert_extends_ttl_so_alert_survives_past_original_expiry() {
    let (env, client) = setup();
    let owner = Address::generate(&env);
    let target = Address::generate(&env);

    let id = client.register_alert(
        &owner,
        &target,
        &String::from_str(&env, "alert"),
        &String::from_str(&env, "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
        &vec![&env, String::from_str(&env, "rule:transfer")],
        &None,
    );

    // Advance by half DEFAULT_TTL — the entry is still alive but halfway to expiry.
    env.ledger().with_mut(|l| l.sequence_number += DEFAULT_TTL / 2);

    // update_alert must extend the TTL back to DEFAULT_TTL from the current ledger.
    client.update_alert(
        &owner,
        &id,
        &vec![&env, String::from_str(&env, "rule:mint")],
        &true,
    );

    // The alert must still be readable immediately after the update.
    assert!(
        client.get_alert(&id).is_some(),
        "alert must be readable right after update_alert"
    );

    // Advance another half DEFAULT_TTL + 1 — the *original* TTL window has
    // now been fully consumed (DEFAULT_TTL / 2 + DEFAULT_TTL / 2 + 1 > DEFAULT_TTL),
    // but the bump during update_alert should have reset the clock. The alert
    // must still be readable.
    env.ledger().with_mut(|l| l.sequence_number += DEFAULT_TTL / 2 + 1);

    assert!(
        client.get_alert(&id).is_some(),
        "alert must still be readable after original TTL window would have elapsed, \
         because update_alert extended it"
    );
}

/// `bump_alert` must clamp the requested TTL to `MAX_TTL` (#566).
///
/// Requesting `MAX_TTL * 2` must not extend the entry beyond `MAX_TTL`
/// ledgers from the bump: after advancing `MAX_TTL + 1` ledgers the alert
/// must be gone.
#[test]
fn bump_alert_caps_ttl_at_max_ttl() {
    let (env, client) = setup();
    let owner = Address::generate(&env);
    let target = Address::generate(&env);

    let id = client.register_alert(
        &owner,
        &target,
        &String::from_str(&env, "alert"),
        &String::from_str(&env, "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
        &vec![&env, String::from_str(&env, "rule:transfer")],
        &None,
    );

    // Request a TTL well above MAX_TTL; it must be clamped.
    client.bump_alert(&owner, &id, &(MAX_TTL * 2));

    // Still readable just before the capped TTL elapses.
    env.ledger().with_mut(|l| l.sequence_number += MAX_TTL - 1);
    assert!(
        client.get_alert(&id).is_some(),
        "alert must be readable before the capped MAX_TTL elapses"
    );

    // One ledger past MAX_TTL from the bump the entry must have expired,
    // proving the requested MAX_TTL * 2 was not honoured.
    env.ledger().with_mut(|l| l.sequence_number += 2);
    assert!(
        client.get_alert(&id).is_none(),
        "alert must expire at MAX_TTL, not at the requested new_ttl"
    );
}
