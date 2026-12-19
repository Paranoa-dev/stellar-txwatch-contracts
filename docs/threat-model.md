# Threat Model: Watcher Authorization System

## Overview

The `WatcherRegistry` contract stores a set of authorized watcher node addresses on-chain. Only addresses registered by an admin may act as watchers in the Tx-wat system.

The `AlertRegistry` contract stores per-owner alert configurations (webhook hashes and rule definitions) that off-chain watchers poll to decide what to monitor. This document covers the threat analysis for both registries.

---

## Assets

| Asset | Description |
|---|---|
| Watcher registry | The on-chain list of authorized watcher addresses |
| Admin authority | The ability to add/remove watchers and transfer admin |
| Alert configurations | Per-owner alert rules and webhook hashes stored in `AlertRegistry` |
| Owner index | The mapping of owners to their registered alert IDs |

---

## Trust Assumptions

- **Admin keypair is secure.** The admin Stellar account is assumed to be controlled by a trusted operator. Compromise of the admin key is out of scope for the contract itself.
- **Stellar protocol integrity.** The contract relies on `require_auth()` from the Soroban SDK. It trusts that the Stellar network correctly enforces signature verification.
- **Soroban re-entrancy model.** Soroban executes contract calls atomically and does not support classic callback-based re-entrancy into the same stateful contract within a single transaction. The registry contracts do not invoke other contracts during state mutation, so cross-contract callers cannot cause re-entrant state changes.
- **Watcher nodes are honest once authorized.** The contract only controls *who* may be a watcher, not *what* an authorized watcher does off-chain.
- **Owners are responsible for their own alert rules.** The `AlertRegistry` validates structure but cannot judge whether a rule is semantically meaningful or safe to evaluate.

---

## What the Contract Protects Against

- **Unauthorized watcher registration.** Only the current admin can call `register_watcher` or `remove_watcher`. Any unsigned or incorrectly signed call is rejected at the protocol level.
- **Admin hijacking via direct call.** `transfer_admin` requires the current admin's auth signature, preventing an attacker from reassigning admin without controlling the current admin key.
- **Replay attacks.** Stellar's sequence number mechanism prevents replaying previously valid transactions.
- **Unauthorized alert mutation.** `AlertRegistry` mutations require the owning account's `require_auth()`, so only the owner can create, update, or remove their own alerts.

---

## What the Contract Does NOT Protect Against

- **Compromised admin key.** If the admin keypair is stolen, an attacker can register arbitrary watchers or transfer admin to themselves. No multi-sig or time-lock is enforced at the contract level.
- **Malicious behavior by authorized watchers.** Once a watcher is registered, the contract has no visibility into what that node does off-chain (e.g., sending false alerts, ignoring events).
- **Front-running.** Because Stellar transactions are public before finalization, an observer could attempt to front-run an admin action, though the practical impact is low given the permissioned nature of the registry.
- **Social engineering of the admin.** The contract cannot prevent an admin from being tricked into registering a malicious watcher address.
- **Denial of service.** A malicious admin (or compromised key) could remove all watchers, halting the monitoring system. No minimum-watcher-count enforcement exists.
- **Semantic validity of alert rules.** `AlertRegistry` cannot determine whether a rule is well-formed for the off-chain evaluator; a structurally valid but pathological rule may still burden watchers.
- **Off-chain cache staleness.** The contract cannot force watchers to re-read state; watchers must poll or subscribe to events to stay current.

---

## Attack Scenarios

### 1. Attacker tries to register themselves as a watcher
**Vector:** Call `register_watcher` without admin auth.  
**Outcome:** Rejected by `require_auth()`. No state change.

### 2. Admin key is compromised
**Vector:** Attacker obtains the admin private key and calls `register_watcher` or `transfer_admin`.  
**Outcome:** Attacker gains full control of the registry. **Mitigation outside contract scope** — use hardware wallets, multi-sig accounts, or key rotation procedures.

### 3. Authorized watcher goes rogue
**Vector:** A legitimately registered watcher node starts sending false or malicious alerts.  
**Outcome:** The contract cannot detect this. **Mitigation:** Admin removes the watcher via `remove_watcher`; off-chain monitoring of watcher behavior is required.

### 4. Admin removes all watchers (accidental or malicious)
**Vector:** Admin calls `remove_watcher` for every registered address.  
**Outcome:** No watchers remain; the monitoring system stops functioning. **Mitigation outside contract scope** — operational procedures and alerts on registry changes.

---

## AlertRegistry Attack Scenarios

### A1. Owner registers alerts with invalid rules to DoS the watcher
**Vector:** An owner submits `register_alert` with rule definitions that are structurally accepted on-chain but pathological for the off-chain evaluator (e.g., extremely large rule sets, deeply nested conditions, or rules that trigger excessive computation).  
**Outcome:** Watchers that naively evaluate every rule may stall, drop other owners' alerts, or exhaust their compute budget — degrading monitoring for all users.  
**Mitigation:** `AlertRegistry` enforces per-alert size and rule-count bounds at registration time. Off-chain watchers must additionally apply evaluation timeouts and per-owner quotas, and isolate rule evaluation so one owner's rules cannot starve others. Tracked as a follow-up issue for watcher-side rule sandboxing.

### A2. Owner registers maximum number of alerts to fill owner index and exhaust storage budget
**Vector:** An owner repeatedly calls `register_alert` up to the per-owner cap, inflating their entry in the owner index and consuming contract storage (and the associated rent budget).  
**Outcome:** Storage costs rise and the owner index grows, increasing iteration cost for watchers that scan all alerts. If the cap is too high, a single owner can crowd out others' visibility.  
**Mitigation:** `AlertRegistry` enforces a hard per-owner alert cap and rejects registrations beyond it. Watchers should paginate the owner index rather than loading it wholesale. Tracked as a follow-up issue to review the cap value against expected storage rent.

### A3. Attacker front-runs an alert registration to claim a target contract before the legitimate owner
**Vector:** An attacker observes a pending `register_alert` for a target contract and submits their own registration for the same target with a higher fee, hoping to be ordered first.  
**Outcome:** Because alerts are keyed by owner, the attacker's registration does not overwrite the legitimate owner's entry — both coexist. The realistic impact is limited to watcher noise and index inflation, not theft of the alert.  
**Mitigation:** Alerts are namespaced per owner and mutations require the owner's `require_auth()`, so an attacker cannot claim another owner's alert slot. Watchers should treat duplicate target registrations as independent and deduplicate off-chain.

### A4. Admin abuses `remove_alert_by_admin` to delete legitimate alerts without owner consent
**Vector:** A malicious or compromised admin calls `remove_alert_by_admin` on an owner's alert.  
**Outcome:** The owner's alert is silently removed, disabling monitoring for that owner without their knowledge.  
**Mitigation:** Admin removal is intended only for abuse response. Every admin removal should emit an event so owners and watchers can detect it, and operational procedures should require logging and review. Tracked as a follow-up issue to add an audit trail / event for admin removals.

### A5. Off-chain watcher caches stale alert data after an owner updates rules
**Vector:** An owner calls `update_alert` to change rules or webhook hash, but a watcher continues evaluating the cached pre-update configuration.  
**Outcome:** The watcher fires alerts based on outdated rules or posts to a stale webhook, causing missed or misdirected notifications.  
**Mitigation:** `AlertRegistry` emits an event on every alert mutation. Watchers must subscribe to these events (or re-read state on a bounded interval) and invalidate their cache on update. Tracked as a follow-up issue to document the watcher cache-invalidation contract.

### A6. ID counter overflow at `u64::MAX`
**Vector:** The alert ID counter is incremented on every registration. If it ever reaches `u64::MAX`, the next increment overflows.  
**Outcome:** Theoretical only — reaching `u64::MAX` registrations is infeasible in practice. If it occurred, registration would panic or wrap depending on the arithmetic used, potentially colliding IDs.  
**Mitigation:** Registration uses checked arithmetic so overflow panics rather than wrapping, preventing ID collisions. The bound is documented here for completeness; no operational action is required.

---

## WatcherRegistry Threat Model

This section covers threats specific to `WatcherRegistry`. Each threat lists the attack, the contract behavior, and the residual risk.

### W1. Unauthorized watcher registration

**Vector:** An attacker calls `register_watcher`, `batch_register_watchers`, or `replace_watcher` to add their own address to the watcher set.
**Contract behavior:** Each of these functions requires admin authorization through `require_auth()`. A call without a valid admin signature is rejected before any state changes.
**Residual risk:** None at the contract level, as long as the admin key is intact. An attacker who holds the admin key is covered by W2.

### W2. Admin key compromise

**Vector:** The admin key is stolen. The attacker can then register arbitrary watchers, call `clear_all_watchers`, `transfer_admin`, or `add_admin`, or pause the registry.
**Contract behavior:** The contract does not limit what the admin can do. Multi-admin mode (`add_admin`) does not change this, because any admin has full authority. `remove_admin` refuses to remove the last admin (`LastAdmin`), so the registry is never left without one.
**Mitigation outside contract scope:** Hardware wallets or multi-sig admin accounts, plus a documented key-rotation procedure. Monitor `admin` events (`add`, `remove`, `transfer`) so an unexpected change is noticed quickly.
**Residual risk:** High. A single compromised admin key gives full control of the watcher set.

### W3. Watcher list exhaustion (`MAX_WATCHERS`)

**Vector:** An attacker with admin access (W2) or a runaway admin script fills the watcher list up to `MAX_WATCHERS` (1,000). Once full, further `register_watcher` calls return `WatcherLimitExceeded`. `batch_register_watchers` checks the combined total the same way.
**Contract behavior:** The cap is enforced on every registration path, so the list cannot grow beyond 1,000 entries. Reads and `is_authorized` are not affected.
**Operational effect:** Legitimate watchers cannot be added until existing entries are removed. Removing a stale watcher with `remove_watcher` frees a slot.
**Mitigation:** Watchers should renew (`renew_watcher`) before expiry, and operators should remove decommissioned watchers promptly. Alert when `get_watcher_count` approaches the cap.
**Residual risk:** Medium. The cap bounds storage cost, but a full list blocks onboarding.

### W4. Paused-registry denial of service

**Vector:** The admin calls `set_paused(true)`, either by mistake or after a compromise (W2).
**Contract behavior:** While paused, every state-changing function returns `ContractPaused`. These include `register_watcher`, `remove_watcher`, `replace_watcher`, `batch_register_watchers`, `renew_watcher`, `clear_all_watchers`, `add_admin`, `remove_admin`, and `transfer_admin`. Read functions and `is_authorized` / `is_watcher_authorized` keep working, so watchers that are already registered continue to operate.
**Impact:** Watcher membership cannot change during a pause. A paused registry does not stop existing watchers from being authorized, but it does block emergency removal of a rogue watcher.
**Mitigation:** Pause only with a documented reason, and unpause as soon as the incident is resolved. Keep an admin key available to unpause even when the primary admin is unavailable (see W2).
**Residual risk:** Medium. A pause can freeze the response to an active incident, so pausing should be a deliberate, logged decision.

---

## Re-entrancy Safety: `AlertRegistry` → `WatcherRegistry` Cross-Contract Call

### Context

`AlertRegistry` optionally calls `WatcherRegistry::is_watcher_authorized` from
the gated read functions (`get_alerts_for_contract`, `get_alerts_by_owner`, and
their paginated variants) when a watcher registry address has been configured via
`set_watcher_registry`. This is the only cross-contract call in the system.

### Why the call is safe

`is_watcher_authorized` is a **pure read**. Its Rust signature is:

```rust
pub fn is_watcher_authorized(env: Env, watcher: Address) -> bool
```

It reads `DataKey::Watchers` from `WatcherRegistry`'s own instance storage and
returns a `bool`. It writes nothing — it does not call `env.storage().set()`,
does not emit events, and does not invoke any other contract. Because the
function carries no `mut` state and touches only `WatcherRegistry` storage, it
cannot observe or alter any `AlertRegistry` state mid-flight.

Soroban's execution model reinforces this. Within a single transaction all
contract invocations run sequentially inside the same host-function call stack.
There is no async scheduling, no interrupt mechanism, and no way for an in-flight
call to yield and re-enter the calling contract before it returns. The call from
`AlertRegistry` to `WatcherRegistry::is_watcher_authorized` completes fully and
returns a `bool` before `AlertRegistry` resumes. At no point is `AlertRegistry`
state observable by `WatcherRegistry`.

### What would need to change for re-entrancy to become a risk

Re-entrancy could become a concern if any of the following were introduced:

1. **`is_watcher_authorized` calls back into `AlertRegistry`.** If the function
   were changed to invoke `AlertRegistry` (e.g. to validate gating logic), it
   would re-enter while the caller is mid-execution. The fix is the same: ensure
   the cross-called function never writes to or reads from the calling contract.

2. **A mutating entrypoint in `AlertRegistry` calls `WatcherRegistry`.** If a
   write path (e.g. `register_alert`) were to call an external contract *before*
   committing its own state changes, an adversarial callee could observe
   inconsistent intermediate state. The existing read-path usage avoids this
   pattern entirely; any future cross-contract call in a mutation path must
   follow a checks-effects-interactions ordering.

3. **`WatcherRegistry` is replaced with a malicious or unconstrained contract.**
   If the address stored in `DataKey::WatcherRegistry` is changed to a contract
   that calls back into `AlertRegistry`, it could cause re-entrancy. This risk is
   mitigated by the admin-only `set_watcher_registry` guard: only an authorized
   admin can point `AlertRegistry` at a different registry contract.

4. **The Soroban host adds async or callback primitives.** The current safety
   argument depends on the sequential, single-threaded execution model. A
   protocol change that allowed cooperative multitasking within a transaction
   would invalidate the argument and require a re-entrancy guard (e.g. a boolean
   lock in instance storage).

### Mitigations already in place

| Mitigation | Details |
|---|---|
| Read-only cross-contract call | `is_watcher_authorized` performs no writes and returns a `bool`. |
| Soroban atomic execution model | All contract calls in a transaction are sequential; no callback or yield mechanism exists. |
| Admin-only registry configuration | The `WatcherRegistry` address can only be changed by an authorized admin, preventing substitution with a malicious contract. |
| Call site limited to read entrypoints | The cross-contract call is only made from non-mutating query functions; no write path invokes an external contract. |

---

## Entrypoint Authorization Checklist

The following table audits every public entrypoint in both contracts. Each row
confirms whether `require_auth()` is called and whether the appropriate role
guard (`assert_admin` or `assert_owner`) is also applied.

A missing role guard after `require_auth()` would allow any authenticated user
(one who signed the transaction with their own key) to exercise a privileged
operation. This checklist verifies that no such gap exists.

### `WatcherRegistry` entrypoints

| Entrypoint | `require_auth()` | Role guard | Guard type | Notes |
|---|---|---|---|---|
| `initialize` | ✅ `admin.require_auth()` | N/A | — | First call only; no admins exist yet to check against. The signer bootstraps the admin set. |
| `add_admin` | ✅ `caller.require_auth()` | ✅ `guards::assert_admin` | Admin | |
| `remove_admin` | ✅ `caller.require_auth()` | ✅ `guards::assert_admin` | Admin | Also enforces `LastAdmin` guard. |
| `transfer_admin` | ✅ `admin.require_auth()` | ✅ `guards::assert_admin` | Admin | Replaces entire admin set; only valid when exactly one admin exists. |
| `register_watcher` | ✅ `admin.require_auth()` | ✅ `guards::assert_admin` | Admin | Delegates to `register_watcher_inner`. |
| `register_watcher_with_label` | ✅ `admin.require_auth()` | ✅ `guards::assert_admin` | Admin | Delegates to `register_watcher_inner`. |
| `remove_watcher` | ✅ `admin.require_auth()` | ✅ `guards::assert_admin` | Admin | |
| `batch_remove_watchers` | ✅ `admin.require_auth()` | ✅ `assert_admin` (inline) | Admin | |
| `replace_watcher` | ✅ `admin.require_auth()` | ✅ `guards::assert_admin` | Admin | |
| `batch_register_watchers` | ✅ `admin.require_auth()` | ✅ `guards::assert_admin` | Admin | |
| `renew_watcher` | ✅ `admin.require_auth()` | ✅ `guards::assert_admin` | Admin | |
| `clear_all_watchers` | ✅ `admin.require_auth()` | ✅ `guards::assert_admin` | Admin | |
| `set_paused` | ✅ `admin.require_auth()` | ✅ `guards::assert_admin` | Admin | |
| `is_paused` | None | None | — | Read-only; no auth required by design. |
| `is_watcher_authorized` | None | None | — | Read-only query; no auth required by design. |
| `is_watcher_authorized_at` | None | None | — | Read-only query; no auth required by design. |
| `is_authorized` | None | None | — | Alias for `is_watcher_authorized`; read-only. |
| `get_watchers` | None | None | — | Read-only; deprecated alias. |
| `get_watcher_registered_at` | None | None | — | Read-only query; no auth required. |
| `get_admins` | None | None | — | Read-only query; no auth required. |
| `get_admin` | None | None | — | Read-only; returns first admin for backward compatibility. |
| `is_initialized` | None | None | — | Read-only query; no auth required. |
| `is_admin` | None | None | — | Read-only query; no auth required. |
| `get_watcher_count` | None | None | — | Read-only query; no auth required. |

**Result:** Every mutating `WatcherRegistry` entrypoint calls both `require_auth()` and
`assert_admin`. All read-only entrypoints correctly require neither. No gap found.

### `AlertRegistry` entrypoints

| Entrypoint | `require_auth()` | Role guard | Guard type | Notes |
|---|---|---|---|---|
| `initialize` | None | N/A | — | No auth: bootstrap call writes the first admin set. No prior admin to check. |
| `transfer_admin` | ✅ `admin.require_auth()` | ✅ `assert_admin` | Admin | |
| `add_admin` | ✅ `caller.require_auth()` | ✅ `assert_admin` | Admin | |
| `remove_admin` | ✅ `caller.require_auth()` | ✅ `assert_admin` | Admin | Also enforces `LastAdmin` guard. |
| `set_per_owner_alert_limit` | ✅ `admin.require_auth()` | ✅ `assert_admin` | Admin | |
| `set_paused` | ✅ `admin.require_auth()` | ✅ `assert_admin` | Admin | Intentionally skips `assert_not_paused` so the contract can be unpaused. |
| `set_watcher_registry` | ✅ `admin.require_auth()` | ✅ `assert_admin` | Admin | |
| `register_alert` | ✅ `owner.require_auth()` | ✅ `assert_not_paused` | Owner | No explicit role check needed: any authenticated address may register their own alerts. |
| `batch_register_alerts` | ✅ `caller.require_auth()` | ✅ `assert_not_paused` | Owner | Same as above for each alert in the batch. |
| `pause_alert` | ✅ (via `set_alert_active_by_admin`) | ✅ `assert_admin` | Admin | Only admins may force-pause any alert. |
| `unpause_alert` | ✅ (via `set_alert_active_by_admin`) | ✅ `assert_admin` | Admin | Only admins may force-unpause any alert. |
| `update_alert` | ✅ `caller.require_auth()` | ✅ `assert_owner` | Owner | Verifies `caller == config.owner`. |
| `set_alert_active` | ✅ `caller.require_auth()` | ✅ `assert_owner` | Owner | Verifies `caller == config.owner`. |
| `update_webhook` | ✅ `caller.require_auth()` | ✅ `assert_owner` | Owner | Verifies `caller == config.owner`. |
| `propose_webhook` | ✅ `caller.require_auth()` | ✅ `assert_owner` | Owner | Verifies `caller == config.owner`. |
| `confirm_webhook` | ✅ `caller.require_auth()` | ✅ `assert_owner` | Owner | Verifies `caller == config.owner`. |
| `update_label` | ✅ `caller.require_auth()` | ✅ `assert_owner` | Owner | Verifies `caller == config.owner`. |
| `remove_alert` | ✅ `caller.require_auth()` | ✅ `assert_owner` | Owner | Verifies `caller == config.owner`. |
| `remove_alert_by_admin` | ✅ `admin.require_auth()` | ✅ `assert_admin` | Admin | Bypasses owner check by design. |
| `set_delegate` | ✅ `caller.require_auth()` | ✅ `assert_owner` | Owner | Verifies `caller == config.owner`. |
| `renew_alert_ttl` | ✅ `caller.require_auth()` | ✅ owner-or-delegate check | Owner / Delegate | Verifies `caller == config.owner` or `caller == delegate`. |
| `bump_alert` | None | None | — | Intentionally auth-free; any address may extend an alert's TTL (keeper use case). No state mutation beyond TTL extension. |
| `bulk_renew_ttl` | None | None | — | Same as `bump_alert`; auth-free keeper operation. |
| `validate_alert_input` | None | None | — | Dry-run only; writes no state; auth-free by design. |
| `get_alerts_for_contract` | None | ✅ `assert_watcher_if_configured` | Watcher | Requires watcher registration when a registry is configured; no key-signing auth needed for reads. |
| `get_alert_ids_for_contract` | None | ✅ `assert_watcher_if_configured` | Watcher | Same as above. |
| `get_alert_count_for_contract` | None | None | — | Ungated count; reveals only a number, not configs. |
| `get_alert_ids_by_owner` | None | ✅ `assert_watcher_if_configured` | Watcher | Gated when registry is configured. |
| `get_alert_ids_by_owner_paginated` | None | None | — | Ungated pagination helper. |
| `get_alerts_by_owner` | None | ✅ `assert_watcher_if_configured` | Watcher | Gated when registry is configured. |
| `get_alerts_by_owner_paginated` | None | ✅ `assert_watcher_if_configured` | Watcher | Gated when registry is configured. |
| `get_alert` | None | None | — | Ungated single-alert read. |
| `get_alert_active` | None | None | — | Ungated flag read. |
| `get_alert_count` | None | None | — | Ungated global counter read. |
| `get_alert_summary` | None | None | — | Ungated summary read. |
| `get_per_owner_alert_limit` | None | None | — | Ungated config read. |
| `is_paused` | None | None | — | Ungated flag read. |
| `get_watcher_registry` | None | None | — | Ungated config read. |
| `get_admin` | None | None | — | Ungated backward-compat read. |
| `get_admins` | None | None | — | Ungated admin-set read. |
| `get_delegate` | None | None | — | Ungated read. |
| `get_modified_since` | None | None | — | Ungated read. |
| `bump_next_id` | ✅ `admin.require_auth()` | ✅ `assert_admin` | Admin | Reserved for migration use. |

**Result:** Every `AlertRegistry` entrypoint that mutates state or returns sensitive
watcher-gated data applies the appropriate guard. Auth-free entrypoints are either
read-only, TTL-extension-only (keeper pattern), or dry-run helpers. No gap found.

---

## Security Properties Summary

| Property | Enforced by contract |
|---|---|
| Only admin can modify the registry | ✅ |
| Admin transfer requires current admin auth | ✅ |
| Replay protection | ✅ (Stellar protocol) |
| Only owner can mutate their own alerts | ✅ |
| Per-owner alert cap enforced | ✅ |
| Alert ID overflow prevented (checked arithmetic) | ✅ |
| Re-entrancy safety (cross-contract read) | ✅ (read-only call + Soroban atomic model) |
| All mutating entrypoints require auth + role guard | ✅ (see checklist above) |
| Admin key compromise protection | ❌ |
| Off-chain watcher behavior enforcement | ❌ |
| Multi-sig / time-lock on admin actions | ❌ |
| Semantic validity of alert rules | ❌ |
| Off-chain cache freshness | ❌ |
