use soroban_sdk::{contracttype, Address, Env, IntoVal, String, TryFromVal, Val, Vec};

/// Maximum number of items accepted by any batched entrypoint, including
/// `batch_register_alerts` and `bulk_renew_ttl`.
pub const MAX_BATCH_SIZE: u32 = 20;

// ── Newtypes ──────────────────────────────────────────────────────────────────

/// A strongly-typed wrapper around the raw `u64` alert identifier.
///
/// Several entrypoints accept both a `config_id: u64` (an alert ID) and a
/// `since: u64` (a ledger timestamp). Using the same primitive type for both
/// makes it easy to pass a timestamp where an ID is expected without any
/// compile-time error. `AlertId` provides a distinct type so the compiler
/// rejects such mixups at the call site.
///
/// # Soroban ABI
/// `AlertId` is declared with `#[contracttype]`, which makes it a
/// `ScVal::Map` on the wire (a single-field struct). This changes the XDR
/// shape compared to a bare `u64`, which becomes `ScVal::U64`. Existing
/// TypeScript clients that pass plain numbers must be updated to wrap the
/// value: `{ AlertId: { inner: BigInt(id) } }`. See the bindings README for
/// migration guidance.
///
/// # Constructing
/// ```rust
/// let id = AlertId { inner: 42u64 };
/// ```
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct AlertId {
    /// The raw monotonic counter value assigned at registration time.
    pub inner: u64,
}

impl AlertId {
    /// Wrap a raw counter value.
    pub fn new(raw: u64) -> Self {
        Self { inner: raw }
    }

    /// Unwrap back to the raw `u64` for storage key construction and
    /// arithmetic (e.g. incrementing the counter).
    pub fn raw(&self) -> u64 {
        self.inner
    }
}

// Manual `IntoVal` / `TryFromVal` are not required: `#[contracttype]` on a
// struct derives them automatically via the Soroban SDK macro expansion.
// The impls below are thin convenience wrappers that delegate to the derived
// trait implementations so callers can use `AlertId` wherever `Val` is expected.

impl IntoVal<Env, Val> for AlertId {
    fn into_val(&self, env: &Env) -> Val {
        // Delegate to the contracttype-derived impl via the struct's ScVal encoding.
        soroban_sdk::IntoVal::<Env, soroban_sdk::RawVal>::into_val(self, env).into()
    }
}

impl TryFromVal<Env, Val> for AlertId {
    type Error = soroban_sdk::ConversionError;

    fn try_from_val(env: &Env, val: &Val) -> Result<Self, Self::Error> {
        // Delegate to the contracttype-derived impl.
        soroban_sdk::TryFromVal::<Env, soroban_sdk::RawVal>::try_from_val(env, &(*val).into())
    }
}

// ── Label newtype ─────────────────────────────────────────────────────────────

/// Maximum byte length of an alert or watcher label.
///
/// Shared by `AlertRegistry` and `WatcherRegistry`. The alert-registry
/// previously used a 128-byte cap and the watcher-registry used 64 bytes;
/// 128 bytes is kept here for backwards compatibility with existing alerts.
pub const MAX_LABEL_BYTES: u32 = 128;

/// A validated human-readable label for an alert or watcher.
///
/// # Purpose
/// Label validation (maximum byte length) was previously duplicated across
/// `register_alert`, `register_watcher_with_label`, `batch_register_alerts`,
/// and `update_alert`. `Label` centralises that guard: constructing a `Label`
/// via [`Label::try_from_str`] is the only way to get a valid label value,
/// so entrypoints only need to call that constructor once.
///
/// # Soroban ABI
/// `Label` is a `#[contracttype]` single-field struct. On the wire it is an
/// `ScVal::Map` wrapping the inner `String`. TypeScript callers that currently
/// pass a plain string must wrap it: `{ Label: { inner: "my label" } }`. See
/// the bindings README for migration guidance.
///
/// # Constructing
/// ```rust
/// let label = Label::try_from_str(&env, "my alert").expect("label too long");
/// ```
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Label {
    /// The raw validated label string.
    pub inner: String,
}

impl Label {
    /// Construct a `Label` from a Soroban `String`, returning
    /// `Err(ContractError::LabelTooLong)` when the byte length exceeds
    /// [`MAX_LABEL_BYTES`].
    ///
    /// This is the canonical validation point: every entrypoint that accepts a
    /// label must call this constructor instead of validating inline.
    pub fn try_from_str(
        _env: &Env,
        s: String,
    ) -> Result<Self, crate::ContractError> {
        if s.len() > MAX_LABEL_BYTES {
            return Err(crate::ContractError::LabelTooLong);
        }
        Ok(Self { inner: s })
    }

    /// Borrow the inner `String` without consuming the `Label`.
    pub fn as_str(&self) -> &String {
        &self.inner
    }

    /// Consume the `Label` and return the inner `String`.
    pub fn into_inner(self) -> String {
        self.inner
    }
}

impl IntoVal<Env, Val> for Label {
    fn into_val(&self, env: &Env) -> Val {
        soroban_sdk::IntoVal::<Env, soroban_sdk::RawVal>::into_val(self, env).into()
    }
}

impl TryFromVal<Env, Val> for Label {
    type Error = soroban_sdk::ConversionError;

    fn try_from_val(env: &Env, val: &Val) -> Result<Self, Self::Error> {
        soroban_sdk::TryFromVal::<Env, soroban_sdk::RawVal>::try_from_val(env, &(*val).into())
    }
}



// ── Errors ────────────────────────────────────────────────────────────────────

// `ContractError` is defined once, in `lib.rs`, which is the enum the compiled
// contract actually returns. Re-export it here so there is a single source of truth.
pub use crate::ContractError;

// ── Storage keys ──────────────────────────────────────────────────────────────

/// Storage key variants used to address persistent and instance entries.
#[contracttype]
pub enum DataKey {
    /// Stores an [`AlertConfig`] keyed by its numeric ID.
    Alert(u64),
    /// Stores the list of alert IDs owned by a given address.
    OwnerIndex(Address),
    /// Stores the list of alert IDs watching a given contract address.
    ContractIndex(Address),
    /// Monotonic counter used to generate unique alert IDs.
    NextId,
    /// Stores the per-owner rate-limit state ([`RateLimitState`]).
    RateLimit(Address),
    /// Stores the contract-level pause flag (`bool`).
    Paused,
}

// ── Data types ────────────────────────────────────────────────────────────────

/// Per-owner rate-limit bookkeeping stored in instance storage.
///
/// Tracks how many alerts an owner has registered within the current window
/// and the ledger sequence at which that window started.
#[contracttype]
#[derive(Clone)]
pub struct RateLimitState {
    /// Ledger sequence at which the current window began.
    pub window_start: u32,
    /// Number of registrations recorded in the current window.
    pub count: u32,
}

/// Input payload for a single alert in a `batch_register_alerts` call.
///
/// All fields mirror the per-alert parameters of `register_alert`; the owner
/// is taken from the `caller` argument of `batch_register_alerts` instead of
/// being stored here.
#[contracttype]
#[derive(Clone)]
pub struct AlertInput {
    /// Contract address to watch.
    pub target_contract: Address,
    /// Human-readable label (max 128 bytes).
    pub label: String,
    /// SHA-256 hex digest of the webhook URL.
    pub webhook_hash: String,
    /// Rule identifiers that trigger the alert.
    pub rules: Vec<String>,
}

/// On-chain configuration for a single alert.
///
/// Stored under [`DataKey::Alert`] with a default TTL of `DEFAULT_TTL` ledgers
/// (~24 hours). Use `AlertRegistry::bump_alert` to extend up to `MAX_TTL`.
/// See `docs/ttl.md` for expiry details.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AlertConfig {
    /// Human-readable label for the alert (max 128 bytes).
    pub label: String,
    /// SHA-256 hex digest of the webhook URL (the raw URL is never stored on-chain).
    pub webhook_hash: String,
    /// List of rule identifiers that trigger this alert (e.g. `"rule:transfer"`).
    pub rules: Vec<String>,
    /// Address that owns and may mutate this alert.
    pub owner: Address,
    /// Contract address being watched.
    pub target_contract: Address,
    /// Ledger timestamp at the time of registration.
    pub created_at: u64,
    /// Ledger timestamp of the most recent update.
    pub updated_at: u64,
    /// Whether the alert is currently active.
    pub active: bool,
    /// Pending webhook hash proposed via `propose_webhook` but not yet confirmed.
    ///
    /// `None` means no rotation is in progress. Once the owner calls
    /// `confirm_webhook`, this value is promoted to `webhook_hash` and cleared.
    /// This two-step flow prevents a window where the old webhook is deactivated
    /// before the new one is confirmed by the off-chain watcher.
    pub pending_webhook_hash: Option<String>,
}

/// Event payload emitted once per alert renewed by `bulk_renew_ttl`.
///
/// Mirrors the `alert.bump` event emitted by `bump_alert` so off-chain
/// indexers can consume both single and bulk renewals uniformly.
#[contracttype]
#[derive(Clone)]
pub struct BulkRenewEvent {
    /// ID of the alert whose TTL was extended.
    pub config_id: u64,
    /// Ledger sequence at which the renewal occurred.
    pub ledger: u32,
}
