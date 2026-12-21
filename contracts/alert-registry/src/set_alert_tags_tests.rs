// SPDX-License-Identifier: Apache-2.0
//! Tests for `set_alert_tags` — a dedicated entrypoint for tag mutation
//! without touching other alert fields (#588).

#![cfg(test)]

use soroban_sdk::{
    symbol_short, testutils::Address as _, testutils::Events as _, vec, Address, Env, FromVal,
    IntoVal, String, Val, Vec,
};

use crate::{AlertRegistry, AlertRegistryClient, ContractError};

fn setup() -> (Env, Address, AlertRegistryClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(AlertRegistry, ());
    let client = AlertRegistryClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize(&admin);
    (env, admin, client)
}

fn register(env: &Env, client: &AlertRegistryClient<'static>, owner: &Address) -> u64 {
    let target = Address::generate(env);
    client.register_alert(
        owner,
        &target,
        &String::from_str(env, "my alert"),
        &String::from_str(
            env,
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        ),
        &vec![env, String::from_str(env, "rule:transfer")],
        &Some(vec![env, String::from_str(env, "original-tag")]),
    )
}

#[test]
fn owner_can_replace_tags() {
    let (env, _admin, client) = setup();
    let owner = Address::generate(&env);
    let id = register(&env, &client, &owner);

    let new_tags = Some(vec![
        &env,
        String::from_str(&env, "prod"),
        String::from_str(&env, "critical"),
    ]);
    client.set_alert_tags(&owner, &id, &new_tags);

    let stored = client.get_alert(&id).unwrap().tags;
    assert_eq!(stored, new_tags);
}

#[test]
fn owner_can_clear_tags_by_passing_none() {
    let (env, _admin, client) = setup();
    let owner = Address::generate(&env);
    let id = register(&env, &client, &owner);

    client.set_alert_tags(&owner, &id, &None);
    assert_eq!(client.get_alert(&id).unwrap().tags, None);
}

#[test]
fn other_fields_are_untouched() {
    let (env, _admin, client) = setup();
    let owner = Address::generate(&env);
    let id = register(&env, &client, &owner);
    let before = client.get_alert(&id).unwrap();

    client.set_alert_tags(
        &owner,
        &id,
        &Some(vec![&env, String::from_str(&env, "new")]),
    );
    let after = client.get_alert(&id).unwrap();

    assert_eq!(after.label, before.label);
    assert_eq!(after.webhook_hash, before.webhook_hash);
    assert_eq!(after.rules, before.rules);
    assert_eq!(after.active, before.active);
    assert_eq!(after.owner, before.owner);
    assert_eq!(after.target_contract, before.target_contract);
}

#[test]
fn non_owner_is_rejected() {
    let (env, _admin, client) = setup();
    let owner = Address::generate(&env);
    let stranger = Address::generate(&env);
    let id = register(&env, &client, &owner);

    let result = client.try_set_alert_tags(
        &stranger,
        &id,
        &Some(vec![&env, String::from_str(&env, "x")]),
    );
    assert_eq!(result, Err(Ok(ContractError::Unauthorized.into())));
}

#[test]
fn unknown_alert_returns_not_found() {
    let (env, _admin, client) = setup();
    let caller = Address::generate(&env);
    let result = client.try_set_alert_tags(&caller, &9999, &None);
    assert_eq!(result, Err(Ok(ContractError::AlertNotFound.into())));
}

#[test]
fn rejected_while_paused() {
    let (env, admin, client) = setup();
    let owner = Address::generate(&env);
    let id = register(&env, &client, &owner);

    client.set_paused(&admin, &true);
    let result = client.try_set_alert_tags(&owner, &id, &None);
    assert_eq!(result, Err(Ok(ContractError::ContractPaused.into())));
}

#[test]
fn too_many_tags_is_rejected() {
    let (env, _admin, client) = setup();
    let owner = Address::generate(&env);
    let id = register(&env, &client, &owner);

    // MAX_TAGS is 10; pass 11.
    let mut tags: Vec<String> = Vec::new(&env);
    for i in 0u32..11 {
        tags.push_back(String::from_str(&env, &soroban_sdk::testutils::arbitrary::std::format!("t{i}")));
    }
    let result = client.try_set_alert_tags(&owner, &id, &Some(tags));
    assert_eq!(result, Err(Ok(ContractError::TooManyTags.into())));
}

#[test]
fn emits_alert_tags_event() {
    let (env, _admin, client) = setup();
    let owner = Address::generate(&env);
    let id = register(&env, &client, &owner);

    client.set_alert_tags(
        &owner,
        &id,
        &Some(vec![&env, String::from_str(&env, "prod")]),
    );

    let expected: Vec<Val> =
        (symbol_short!("alert"), symbol_short!("tags")).into_val(&env);
    let event = env
        .events()
        .all()
        .iter()
        .find(|(_, topics, _)| *topics == expected)
        .expect("alert.tags event not found");
    let (ev_id, ev_owner) = <(u64, Address)>::from_val(&env, &event.2);
    assert_eq!(ev_id, id);
    assert_eq!(ev_owner, owner);
}

#[test]
fn update_count_increments() {
    let (env, _admin, client) = setup();
    let owner = Address::generate(&env);
    let id = register(&env, &client, &owner);

    client.set_alert_tags(&owner, &id, &None);
    assert_eq!(client.get_alert_history_count(&id), 1);
}
