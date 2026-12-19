# Event Reference

This document specifies the on-chain events emitted by both contracts.
Events follow the Soroban two-topic convention: `(category, action)`.

Each entry lists the topic pair, data payload type, triggering entrypoint, implementation status, and an example JSON representation for off-chain indexers.

> **Note on status:** `register_alert` and `remove_alert` were the first events implemented.
> All entries marked ✅ are present in the deployed contract source.

---

## AlertRegistry

### `alert.register`

Emitted when a new alert is successfully registered.

| Field | Value |
|---|---|
| Topic 0 | `Symbol("alert")` |
| Topic 1 | `Symbol("register")` |
| Data | `(id: u64, owner: Address, target_contract: Address)` |

**Triggering entrypoint:** `register_alert`

**Status:** ✅ implemented

**Example JSON (off-chain indexer):**
```json
{
  "type": "contract_event",
  "topics": ["alert", "register"],
  "data": {
    "id": 42,
    "owner": "GBXXX...ADDR",
    "target_contract": "CAXXX...CONTRACT"
  }
}
```

---

### `alert.update`

Emitted when an alert's rules or active flag are changed.

| Field | Value |
|---|---|
| Topic 0 | `Symbol("alert")` |
| Topic 1 | `Symbol("update")` |
| Data | `(id: u64, owner: Address, active: bool)` |

**Triggering entrypoint:** `update_alert`

**Status:** ✅ implemented

**Example JSON (off-chain indexer):**
```json
{
  "type": "contract_event",
  "topics": ["alert", "update"],
  "data": {
    "id": 42,
    "owner": "GBXXX...ADDR",
    "active": true
  }
}
```

---

### `alert.webhook`

Emitted when an alert's webhook hash is rotated.

| Field | Value |
|---|---|
| Topic 0 | `Symbol("alert")` |
| Topic 1 | `Symbol("webhook")` |
| Data | `(id: u64, caller: Address)` |

**Triggering entrypoint:** `update_webhook`, `confirm_webhook`

> The new hash is intentionally omitted from the event data — it is already
> stored on-chain and can be read via `get_alert`.  Omitting it keeps the
> event payload small and avoids redundancy.

**Status:** ✅ implemented

**Example JSON (off-chain indexer):**
```json
{
  "type": "contract_event",
  "topics": ["alert", "webhook"],
  "data": {
    "id": 42,
    "caller": "GBXXX...ADDR"
  }
}
```

---

### `alert.wh_prop`

Emitted when the owner proposes a webhook rotation (step 1 of 2) via `propose_webhook`.
The proposed hash is stored as `pending_webhook_hash` and is **not** yet active.

| Field | Value |
|---|---|
| Topic 0 | `Symbol("alert")` |
| Topic 1 | `Symbol("wh_prop")` |
| Data | `(id: u64, caller: Address)` |

**Triggering entrypoint:** `propose_webhook`

> Indexers should treat this event as "rotation pending". The active webhook
> does not change until the matching `alert.webhook` event is seen.

**Status:** ✅ implemented

**Example JSON (off-chain indexer):**
```json
{
  "type": "contract_event",
  "topics": ["alert", "wh_prop"],
  "data": {
    "id": 42,
    "caller": "GBXXX...ADDR"
  }
}
```

---

### `alert.wh_conf` (retired)

An earlier design emitted `alert.wh_conf` from `confirm_webhook`. Issue #204 replaced it with the
canonical `alert.webhook` event, so the current contract **does not emit** `alert.wh_conf`.
Indexers should subscribe to `alert.webhook` for confirmations. Historical ledgers may still
contain `alert.wh_conf` events, and they share the same data shape `(id: u64, caller: Address)`.

**Status:** ⛔ retired (replaced by `alert.webhook` from `confirm_webhook`)

---

### `alert.remove`

Emitted when an alert is removed by its owner or by an admin.

**Owner-initiated removal** (`remove_alert`):

| Field | Value |
|---|---|
| Topic 0 | `Symbol("alert")` |
| Topic 1 | `Symbol("remove")` |
| Data | `(id: u64, caller: Address)` |

**Admin-initiated removal** (`remove_alert_by_admin`):

| Field | Value |
|---|---|
| Topic 0 | `Symbol("alert")` |
| Topic 1 | `Symbol("remove")` |
| Data | `(id: u64, admin: Address, owner: Address)` |

**Triggering entrypoint:** `remove_alert`, `remove_alert_by_admin`

> The event data for admin removals includes both the admin who performed the
> removal **and** the original alert owner.  This allows off-chain indexers
> and audit/compliance systems to correctly attribute the removal without
> having to look up the alert record after deletion.  The two shapes are
> distinguished by tuple arity: owner-initiated events carry 2 fields,
> admin-initiated events carry 3.  See issue #213 for the design rationale.

**Status:** ✅ implemented

**Example JSON — owner-initiated (off-chain indexer):**
```json
{
  "type": "contract_event",
  "topics": ["alert", "remove"],
  "data": {
    "id": 42,
    "caller": "GBXXX...ADDR"
  }
}
```

**Example JSON — admin-initiated (off-chain indexer):**
```json
{
  "type": "contract_event",
  "topics": ["alert", "remove"],
  "data": {
    "id": 42,
    "admin": "GBADMIN...ADDR",
    "owner": "GBOWNER...ADDR"
  }
}
```

---

### `alert.bump`

Emitted when an alert's TTL is extended via `bump_alert`.

| Field | Value |
|---|---|
| Topic 0 | `Symbol("alert")` |
| Topic 1 | `Symbol("bump")` |
| Data | `(id: u64, ttl: u32)` |

**Triggering entrypoint:** `bump_alert`

> `ttl` is the **effective** TTL after clamping to `MAX_TTL` (535 680 ledgers
> ≈ 31 days).  Off-chain indexers can use this event to track renewal activity
> and predict when alerts will next expire.

**Status:** ✅ implemented

**Example JSON (off-chain indexer):**
```json
{
  "type": "contract_event",
  "topics": ["alert", "bump"],
  "data": {
    "id": 42,
    "ttl": 120960
  }
}
```

---

### `alert.tags`

Emitted when an alert's tags are replaced via `update_tags`.

| Field | Value |
|---|---|
| Topic 0 | `Symbol("alert")` |
| Topic 1 | `Symbol("tags")` |
| Data | `(id: u64, caller: Address)` |

**Triggering entrypoint:** `update_tags`

> The new tag set is not included in the event. Read it with `get_alert`.

**Status:** ✅ implemented

**Example JSON (off-chain indexer):**
```json
{
  "type": "contract_event",
  "topics": ["alert", "tags"],
  "data": {
    "id": 42,
    "caller": "GBXXX...ADDR"
  }
}
```

---

### `alert.transfer`

Emitted when an alert changes owner via `transfer_alert_ownership`.

| Field | Value |
|---|---|
| Topic 0 | `Symbol("alert")` |
| Topic 1 | `Symbol("transfer")` |
| Data | `(id: u64, old_owner: Address, new_owner: Address)` |

**Triggering entrypoint:** `transfer_alert_ownership`

> Owner indexes are updated in the same transaction. Indexers should move the
> alert from `old_owner` to `new_owner` on this event. A no-op transfer
> (`new_owner == owner`) emits nothing.

**Status:** ✅ implemented

**Example JSON (off-chain indexer):**
```json
{
  "type": "contract_event",
  "topics": ["alert", "transfer"],
  "data": {
    "id": 42,
    "old_owner": "GBOLD...ADDR",
    "new_owner": "GBNEW...ADDR"
  }
}
```

---

### `admin.init`

Emitted when the admin role is first initialised.

| Field | Value |
|---|---|
| Topic 0 | `Symbol("admin")` |
| Topic 1 | `Symbol("init")` |
| Data | `(admin: Address)` |

**Triggering entrypoint:** `initialize`

**Status:** ✅ implemented

**Example JSON (off-chain indexer):**
```json
{
  "type": "contract_event",
  "topics": ["admin", "init"],
  "data": {
    "admin": "GBXXX...ADDR"
  }
}
```

---

### `admin.transfer`

Emitted when the admin role is transferred to a new address.

| Field | Value |
|---|---|
| Topic 0 | `Symbol("admin")` |
| Topic 1 | `Symbol("transfer")` |
| Data | `(old_admin: Address, new_admin: Address)` |

**Triggering entrypoint:** `transfer_admin`

**Status:** ✅ implemented

**Example JSON (off-chain indexer):**
```json
{
  "type": "contract_event",
  "topics": ["admin", "transfer"],
  "data": {
    "old_admin": "GBOLD...ADDR",
    "new_admin": "GBNEW...ADDR"
  }
}
```

---

### `admin.limit`

Emitted when the per-owner alert limit is changed.

| Field | Value |
|---|---|
| Topic 0 | `Symbol("admin")` |
| Topic 1 | `Symbol("limit")` |
| Data | `(admin: Address, limit: u32)` |

**Triggering entrypoint:** `set_per_owner_alert_limit`

**Status:** ✅ implemented

**Example JSON (off-chain indexer):**
```json
{
  "type": "contract_event",
  "topics": ["admin", "limit"],
  "data": {
    "admin": "GBXXX...ADDR",
    "limit": 10
  }
}
```

### `admin.watcher_reg`

Emitted when the admin changes the watcher registry address used for read gating
(audit trail, #423). Emitted on every successful call.

| Field | Value |
|---|---|
| Topic 0 | `Symbol("admin")` |
| Topic 1 | `Symbol("watcher_reg")` |
| Data | `(admin: Address, watcher_registry: Address)` |

**Triggering entrypoint:** `set_watcher_registry`

**Status:** ✅ implemented

**Example JSON (off-chain indexer):**
```json
{
  "type": "contract_event",
  "topics": ["admin", "watcher_reg"],
  "data": {
    "admin": "GBXXX...ADDR",
    "watcher_registry": "CAWATCHER...CONTRACT"
  }
}
```

---

## WatcherRegistry

The full entrypoint/error/event reference lives in
[`watcher-registry.md`](./watcher-registry.md#events); this section keeps the
per-event indexing details.

### `watcher.register`

Emitted when a new watcher address is authorised.

| Field | Value |
|---|---|
| Topic 0 | `Symbol("watcher")` |
| Topic 1 | `Symbol("register")` |
| Data | `(watcher: Address)` |

**Status:** ✅ implemented (`register_watcher`, `batch_register_watchers`)

---

### `watcher.remove`

Emitted when a watcher address is de-authorised.

| Field | Value |
|---|---|
| Topic 0 | `Symbol("watcher")` |
| Topic 1 | `Symbol("remove")` |
| Data | `(watcher: Address)` |

**Status:** ✅ implemented (`remove_watcher`, `batch_remove_watchers`, `replace_watcher`, `clear_all_watchers`)

> Dependent systems (e.g. `AlertRegistry` watcher-gating, off-chain trust
> stores) **must** subscribe to this event to revoke trust immediately when a
> watcher is deauthorized.  The event is only emitted when the watcher was
> actually present in the registry — removing an unregistered address is a
> silent no-op.

---

### `watcher.replace`

Emitted when a watcher address is rotated for a new one in a single transaction.

| Field | Value |
|---|---|
| Topic 0 | `Symbol("watcher")` |
| Topic 1 | `Symbol("replace")` |
| Data | `(old_watcher: Address, new_watcher: Address)` |

**Status:** ✅ implemented (`replace_watcher`)

---

### `watcher.renew`

Emitted when a watcher's expiry is set or cleared.

| Field | Value |
|---|---|
| Topic 0 | `Symbol("watcher")` |
| Topic 1 | `Symbol("renew")` |
| Data | `(watcher: Address, new_expiry: Option<u64>)` |

**Status:** ✅ implemented (`renew_watcher`)

---

### `watcher.capacity`

Emitted on registration once the watcher set reaches 80% of `MAX_WATCHERS`.

| Field | Value |
|---|---|
| Topic 0 | `Symbol("watcher")` |
| Topic 1 | `Symbol("capacity")` |
| Data | `(count: u32, max: u32)` |

**Status:** ✅ implemented (`register_watcher`, `batch_register_watchers`)

---

### `admin.init`

Emitted when the watcher registry admin is first initialised.

| Field | Value |
|---|---|
| Topic 0 | `Symbol("admin")` |
| Topic 1 | `Symbol("init")` |
| Data | `(admin: Address)` |

**Status:** ✅ implemented (`initialize`)

---

### `admin.add` / `admin.remove`

Emitted when the multi-admin set changes.

| Field | Value |
|---|---|
| Topic 0 | `Symbol("admin")` |
| Topic 1 | `Symbol("add")` / `Symbol("remove")` |
| Data | `(caller: Address, target: Address)` |

**Status:** ✅ implemented (`add_admin`, `remove_admin`). A successful self-removal
additionally emits `("admin", "self_remove")` with data `(caller: Address)`.

---

### `admin.transfer`

Emitted when the entire admin set is replaced with a single new admin.

| Field | Value |
|---|---|
| Topic 0 | `Symbol("admin")` |
| Topic 1 | `Symbol("transfer")` |
| Data | `(old_admin: Address, new_admin: Address)` |

**Status:** ✅ implemented (`transfer_admin`)

---

### `admin.pause` / `admin.unpause`

Emitted when the circuit breaker toggles. Idempotent repeats emit nothing (#446).

| Field | Value |
|---|---|
| Topic 0 | `Symbol("admin")` |
| Topic 1 | `Symbol("pause")` / `Symbol("unpause")` |
| Data | `(admin: Address)` |

**Status:** ✅ implemented (`set_paused`)

---

### `admin.pause` / `admin.unpause`

Emitted when the circuit-breaker state changes via `set_paused`. Idempotent — if the state does not change, no event is emitted.

| Field | Value |
|---|---|
| Topic 0 | `Symbol("admin")` |
| Topic 1 | `Symbol("pause")` or `Symbol("unpause")` |
| Data | `(admin: Address)` |

**Triggering entrypoint:** `set_paused`

**Status:** ✅ implemented

**Example JSON (off-chain indexer):**
```json
{
  "type": "contract_event",
  "topics": ["admin", "pause"],
  "data": {
    "admin": "GBXXX...ADDR"
  }
}
```

## Implementation Notes

- All topics use `symbol_short!` macros, which accept strings up to 9 characters.
- Data tuples are XDR-encoded by the Soroban host; keep them small (≤ 3 fields).
- Off-chain indexers should filter by `(topic0, topic1)` pairs, not by contract
  address alone, to support multi-contract deployments.
- When implementing a planned event, add a test that calls
  `env.events().all()` and asserts the emitted topic/data shape matches this
  spec exactly.
