//! Tests for `replace_watcher` edge cases (#601).

#![cfg(test)]

use soroban_sdk::{testutils::Address as _, Address, Env, Vec};

use crate::{WatcherRegistry, WatcherRegistryClient};

fn setup() -> (Env, WatcherRegistryClient<'static>, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(WatcherRegistry, ());
    let client = WatcherRegistryClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize(&admin);
    (env, client, admin)
}

/// #601 — replace_watcher when new_watcher is already registered
///
/// Register A and B, call replace_watcher(A, B).
/// The old entry for A is removed and B's existing entry remains.
/// Only B should be in the registry (count == 1).
#[test]
fn replace_watcher_when_new_watcher_already_registered_keeps_only_new() {
    let (env, client, admin) = setup();

    let watcher_a = Address::generate(&env);
    let watcher_b = Address::generate(&env);

    client.register_watcher(&admin, &watcher_a, &None, &None);
    client.register_watcher(&admin, &watcher_b, &None, &None);
    assert_eq!(client.get_watcher_count(), 2);

    // Replace A with B — B is already present, so old A entry is removed and
    // B's entry simply remains. No duplicate should be introduced.
    client.replace_watcher(&admin, &watcher_a, &watcher_b);

    assert_eq!(client.get_watcher_count(), 1);

    let watchers = client.get_watchers();
    assert_eq!(watchers.len(), 1);
    assert!(client.is_watcher_authorized(&watcher_b));
    assert!(!client.is_watcher_authorized(&watcher_a));
}

/// #562 — replace_watcher must keep the cached watcher count in sync with the list
///
/// Register A and B, replace A with a fresh watcher C.
/// The count should stay at 2 and match the list length.
#[test]
fn replace_watcher_with_new_watcher_updates_count() {
    let (env, client, admin) = setup();

    let watcher_a = Address::generate(&env);
    let watcher_b = Address::generate(&env);
    let watcher_c = Address::generate(&env);

    client.register_watcher(&admin, &watcher_a, &None, &None);
    client.register_watcher(&admin, &watcher_b, &None, &None);
    assert_eq!(client.get_watcher_count(), 2);

    client.replace_watcher(&admin, &watcher_a, &watcher_c);

    assert_eq!(client.get_watcher_count(), 2);
    assert_eq!(client.get_watchers().len(), 2);
    assert!(client.is_watcher_authorized(&watcher_b));
    assert!(client.is_watcher_authorized(&watcher_c));
    assert!(!client.is_watcher_authorized(&watcher_a));
}

/// #562 — replacing with an already-registered watcher decrements the count
#[test]
fn replace_watcher_with_existing_watcher_updates_count() {
    let (env, client, admin) = setup();

    let watcher_a = Address::generate(&env);
    let watcher_b = Address::generate(&env);

    client.register_watcher(&admin, &watcher_a, &None, &None);
    client.register_watcher(&admin, &watcher_b, &None, &None);
    assert_eq!(client.get_watcher_count(), 2);

    client.replace_watcher(&admin, &watcher_a, &watcher_b);

    assert_eq!(client.get_watcher_count(), 1);
    assert_eq!(client.get_watchers().len(), 1);
}
