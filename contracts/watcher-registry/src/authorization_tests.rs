// SPDX-License-Identifier: Apache-2.0
//! Tests for `is_watcher_authorized` across many watchers, removals, and expiry (#485).
//!
//! The check currently reads the full watcher list on every call. These tests pin the result
//! for each watcher so the lookup can change to a keyed map without altering behavior.

#![cfg(test)]

use soroban_sdk::{testutils::Address as _, testutils::Ledger as _, Address, Env, Vec};

use crate::{WatcherRegistry, WatcherRegistryClient};

const WATCHERS: u32 = 100;

fn setup() -> (Env, WatcherRegistryClient<'static>, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(WatcherRegistry, ());
    let client = WatcherRegistryClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize(&admin);
    (env, client, admin)
}

#[test]
fn every_registered_watcher_is_authorized() {
    let (env, client, admin) = setup();
    let mut watchers: Vec<Address> = Vec::new(&env);
    for _ in 0..WATCHERS {
        let w = Address::generate(&env);
        client.register_watcher(&admin, &w, &None, &None);
        watchers.push_back(w);
    }
    for w in watchers.iter() {
        assert!(client.is_watcher_authorized(&w));
    }
}

#[test]
fn unknown_address_is_not_authorized() {
    let (env, client, admin) = setup();
    for _ in 0..WATCHERS {
        client.register_watcher(&admin, &Address::generate(&env), &None, &None);
    }
    assert!(!client.is_watcher_authorized(&Address::generate(&env)));
}

#[test]
fn removing_one_watcher_does_not_affect_the_others() {
    let (env, client, admin) = setup();
    let mut watchers: Vec<Address> = Vec::new(&env);
    for _ in 0..WATCHERS {
        let w = Address::generate(&env);
        client.register_watcher(&admin, &w, &None, &None);
        watchers.push_back(w);
    }

    let removed = watchers.get(WATCHERS / 2).unwrap();
    client.remove_watcher(&admin, &removed);

    assert!(!client.is_watcher_authorized(&removed));
    for w in watchers.iter() {
        if w != removed {
            assert!(client.is_watcher_authorized(&w));
        }
    }
}

#[test]
fn expired_watcher_is_rejected_and_live_one_is_kept() {
    let (env, client, admin) = setup();
    env.ledger().set_timestamp(1_000);

    let expiring = Address::generate(&env);
    let lasting = Address::generate(&env);
    client.register_watcher(&admin, &expiring, &None, &Some(2_000));
    client.register_watcher(&admin, &lasting, &None, &None);

    assert!(client.is_watcher_authorized(&expiring));

    env.ledger().set_timestamp(2_001);
    assert!(!client.is_watcher_authorized(&expiring));
    assert!(client.is_watcher_authorized(&lasting));
}

#[test]
fn watcher_is_authorized_at_exact_expiry_boundary() {
    let (env, client, admin) = setup();
    env.ledger().set_timestamp(1_000);

    let expiring = Address::generate(&env);
    client.register_watcher(&admin, &expiring, &None, &Some(2_000));

    // Exactly at expires_at the watcher is still authorized.
    env.ledger().set_timestamp(2_000);
    assert!(client.is_watcher_authorized(&expiring));

    // One second past expires_at the watcher is no longer authorized.
    env.ledger().set_timestamp(2_001);
    assert!(!client.is_watcher_authorized(&expiring));
}

#[test]
fn expired_watcher_stays_rejected_while_non_expiring_watcher_remains_authorized() {
    let (env, client, admin) = setup();
    env.ledger().set_timestamp(1_000);

    let expiring = Address::generate(&env);
    let lasting = Address::generate(&env);
    client.register_watcher(&admin, &expiring, &None, &Some(2_000));
    client.register_watcher(&admin, &lasting, &None, &None);

    assert!(client.is_watcher_authorized(&expiring));
    assert!(client.is_watcher_authorized(&lasting));

    // Well past expiry: the expiring watcher is rejected, the lasting one is kept.
    env.ledger().set_timestamp(10_000);
    assert!(!client.is_watcher_authorized(&expiring));
    assert!(client.is_watcher_authorized(&lasting));

    // Further time passing does not re-authorize the expired watcher.
    env.ledger().set_timestamp(100_000);
    assert!(!client.is_watcher_authorized(&expiring));
    assert!(client.is_watcher_authorized(&lasting));
}
