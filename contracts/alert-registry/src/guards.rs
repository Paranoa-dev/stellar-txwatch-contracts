// SPDX-License-Identifier: Apache-2.0
/// Shared guard helpers for the alert registry contract.
//
// This module centralises the authorization and circuit-breaker checks used across
// [`crate::AlertRegistry`]. Keeping them here improves discoverability as the
// contract grows and makes it easy to add future guards in one place.

use soroban_sdk::Env;

use crate::{ContractError, DataKey};

/// Return `Err(ContractPaused)` when the circuit breaker is engaged.
///
/// Invoked at the top of every mutating entry point so that all writes halt
/// while read-only functions remain available.
pub fn assert_not_paused(env: &Env) -> Result<(), ContractError> {
    let paused: bool = env
        .storage()
        .instance()
        .get(&DataKey::Paused)
        .unwrap_or(false);
    if paused {
        return Err(ContractError::ContractPaused);
    }
    Ok(())
}
