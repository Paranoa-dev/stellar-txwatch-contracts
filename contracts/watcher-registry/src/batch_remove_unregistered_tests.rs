//! Tests verifying that `batch_remove_watchers` skips unregistered addresses
//! without error (#600).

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

/// #600 — batch_remove_watchers skips unregistered addresses without error.
///
/// Register two watchers, then batch-remove one registered + one unregistered.
/// The call must succeed, return 1 (only the registered one was removed), and
/// the remaining registered watcher must still be authorized.
#[test]
fn batch_remove_skips_unregistered_address_and_removes_registered_one() {
    let (env, client, admin) = setup();

    let watcher_a = Address::generate(&env);
    let watcher_b = Address::generate(&env);
    let stranger = Address::generate(&env); // never registered

    client.register_watcher(&admin, &watcher_a, &None, &None);
    client.register_watcher(&admin, &watcher_b, &None, &None);
    assert_eq!(client.get_watcher_count(), 2);

    let mut targets: Vec<Address> = Vec::new(&env);
    targets.push_back(watcher_a.clone()); // registered — should be removed
    targets.push_back(stranger);          // not registered — should be skipped

    let removed = client.batch_remove_watchers(&admin, &targets);

    // Exactly one watcher was actually removed.
    assert_eq!(removed, 1);

    // watcher_b is untouched and still authorized.
    assert_eq!(client.get_watcher_count(), 1);
    assert!(client.is_watcher_authorized(&watcher_b));

    // watcher_a is gone.
    assert!(!client.is_watcher_authorized(&watcher_a));
}
