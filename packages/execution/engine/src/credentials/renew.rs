//! Refresh-ahead: renew a login that is close to expiry once, inside a scratch copy fgOS owns, under the account
//! lock, and apply the renewed entry to the real store; and the probe gate for copies of agent origin.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::Value;

use super::apply::{
    apply_renewed_credential, judge_copy, select_provider_entry, ApplyOutcome, ApplyRequest,
    Verdict,
};
use super::copy::{copy_credential_files, CopyOptions};
use super::files::*;
use super::layout::{is_replacement, Layout};
use super::ports::{
    AccountLockGuard, AccountLocks, CredentialProbe, LiveSeatHomes, NoLiveSeatHomes, ProbeRequest,
    ProbeRun, SqliteAdapter,
};
use super::store::*;
use super::{
    credential_home, credential_layout, credential_store_dir, default_refresh_ahead_threshold_ms,
    CredentialSource, DEFAULT_CREDENTIAL_PROBE_TIMEOUT_MS, DEFAULT_RENEWAL_COOLDOWN_MS,
};

const LOCK_MARGIN_MS: u64 = 30_000;
/// Set once the shorter-than-assumed token lifetime has been reported, so it is said once per process.
static LIFETIME_SHORTFALL_REPORTED: AtomicBool = AtomicBool::new(false);
/// Access-token life a renewed login needs beyond the seat's timeout and one renewal call.
const SEAT_RENEWAL_MARGIN_MS: f64 = 10.0 * 60_000.0;
/// Access-token life a running seat's login must still have beyond one probe call before it is taken: the call then
/// uses that token as it is and never renews the copy, which would spend the seat's single-use refresh token.
const LIVE_SEAT_LIFE_MARGIN_MS: f64 = 10.0 * 60_000.0;
/// Calls an agent's copy gets before it is set aside; the count is kept inside the copy's own directory.
const AGENT_COPY_TRIES: u32 = 2;
const TRIES_FILE: &str = ".gate-tries";
/// Written into a copy just before the CLI may redeem its refresh token, and removed when the call renewed
/// nothing. A holder of the account lock that finds it was preceded by a runner that died during the call: the token
/// is spent, and the renewed pair, if any, is in that runner's `.tmp-` staging, which the sweep and doctor report.
const SPENT_FILE: &str = ".gate-spent";

pub struct RefreshOptions<'a> {
    pub locks: &'a dyn AccountLocks,
    pub probe: &'a dyn CredentialProbe,
    pub sqlite: &'a dyn SqliteAdapter,
    pub probe_timeout_ms: u64,
    /// The refresh-ahead window; the default is `default_refresh_ahead_threshold_ms(probe_timeout_ms)`.
    pub threshold_ms: Option<f64>,
    /// How long the seat this login is copied into may run; the window then also covers that timeout plus one call
    /// and a margin, so a login that cannot outlive the seat is renewed before the seat's life check.
    pub seat_timeout_ms: Option<f64>,
    pub cooldown_ms: f64,
    /// How long to wait for the account lock; the default is the probe timeout plus a margin.
    pub lock_wait_ms: Option<u64>,
    /// The seats still running on the store; the newest valid login one of them holds is taken first.
    pub live_seat_homes: &'a dyn LiveSeatHomes,
    pub now: &'a dyn Fn() -> f64,
}

impl<'a> RefreshOptions<'a> {
    pub fn new(
        locks: &'a dyn AccountLocks,
        probe: &'a dyn CredentialProbe,
        sqlite: &'a dyn SqliteAdapter,
        now: &'a dyn Fn() -> f64,
    ) -> Self {
        Self {
            locks,
            probe,
            sqlite,
            probe_timeout_ms: DEFAULT_CREDENTIAL_PROBE_TIMEOUT_MS,
            threshold_ms: None,
            seat_timeout_ms: None,
            cooldown_ms: DEFAULT_RENEWAL_COOLDOWN_MS,
            lock_wait_ms: None,
            live_seat_homes: &NoLiveSeatHomes,
            now,
        }
    }
}

pub const RENEWAL_OWNER_FILE: &str = "renewal-owner.json";

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenewalOwner {
    pub seat: String,
    pub last_renewed_at: String,
}

pub fn is_seat_ended(seat: &str) -> bool {
    if seat == "fgOS refresh-ahead" || seat.ends_with(" (ended)") {
        return false;
    }
    let p = Path::new(seat);
    if p.is_absolute() {
        if !p.exists() {
            return true;
        }
        if p.join("closed.json").exists() || p.join("exit-code.json").exists() {
            return true;
        }
    }
    false
}

pub fn record_renewal_owner(account_dir: &Path, seat: &str, now: f64) -> std::io::Result<()> {
    let res = write_file_atomic(
        &account_dir.join(RENEWAL_OWNER_FILE),
        &format!(
            "{}\n",
            serde_json::json!({
                "seat": seat,
                "lastRenewedAt": iso_from_ms(now),
            })
        ),
    );
    if let Err(ref e) = res {
        eprintln!("fgos: failed to record renewal owner: {e}");
    }
    res
}

pub fn clear_renewal_owner(account_dir: &Path) {
    let _ = fs::remove_file(account_dir.join(RENEWAL_OWNER_FILE));
}

pub fn read_renewal_owner(account_dir: &Path) -> Option<RenewalOwner> {
    let file = account_dir.join(RENEWAL_OWNER_FILE);
    let parsed = read_json_file(&file, false).ok()?;
    let mut seat = parsed.doc.get("seat").and_then(Value::as_str)?.to_owned();
    let last_renewed_at = parsed
        .doc
        .get("lastRenewedAt")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .or_else(|| {
            parsed
                .doc
                .get("lastRenewedAt")
                .and_then(Value::as_f64)
                .map(iso_from_ms)
        })?;
    if is_seat_ended(&seat) {
        seat = format!("{seat} (ended)");
    }
    Some(RenewalOwner {
        seat,
        last_renewed_at,
    })
}

pub fn find_account_renewal_owner(
    runtime_dir: &Path,
    provider: &str,
    account_id: &str,
) -> Option<RenewalOwner> {
    let account_dir = credential_store_dir(runtime_dir, provider, account_id, None)?;
    let mut candidates = Vec::new();
    if let Some(owner) = read_renewal_owner(&account_dir) {
        candidates.push((account_dir.clone(), owner));
    }
    let stores_dir = account_dir.join("stores");
    if let Ok(entries) = fs::read_dir(&stores_dir) {
        let mut store_paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        store_paths.sort();
        for path in store_paths {
            if let Some(owner) = read_renewal_owner(&path) {
                candidates.push((path, owner));
            }
        }
    }
    candidates.sort_by(|(p1, o1), (p2, o2)| {
        o2.last_renewed_at
            .cmp(&o1.last_renewed_at)
            .then_with(|| p1.cmp(p2))
    });
    candidates.into_iter().next().map(|(_, owner)| owner)
}

/// `status` is `fresh`, `renewed`, `failed`, `cooldown` or `skipped`; `reason` is a fixed word. Never a credential.
#[derive(Debug, Clone, PartialEq)]
pub struct RefreshOutcome {
    pub status: &'static str,
    pub reason: String,
    pub owner: Option<String>,
    pub left_behind: Vec<(String, String)>,
}

impl RefreshOutcome {
    pub fn note(&self) -> String {
        crate::credentials::refresh_ahead_note_with_owner(
            self.status,
            Some(&self.reason),
            self.owner.as_deref(),
        )
    }
}

fn outcome(status: &'static str, reason: impl Into<String>) -> RefreshOutcome {
    RefreshOutcome {
        status,
        reason: reason.into(),
        owner: None,
        left_behind: Vec::new(),
    }
}

fn outcome_with_owner(
    status: &'static str,
    reason: impl Into<String>,
    owner: Option<String>,
) -> RefreshOutcome {
    RefreshOutcome {
        status,
        reason: reason.into(),
        owner,
        left_behind: Vec::new(),
    }
}

pub struct RefreshRequest<'a> {
    pub provider: &'a str,
    pub account_id: &'a str,
    pub credential_source: &'a CredentialSource,
    pub runtime_dir: &'a Path,
    /// The user's home directory a leading `~`, `$HOME` or `${HOME}` of the credential home stands for.
    pub home_dir: Option<&'a str>,
}

/// Renew the login of `credential_source` once, in an fgOS-held scratch copy, when it is closer to expiry than the
/// window (the threshold, widened to the seat's timeout plus one call and a margin when a seat timeout is given);
/// apply the renewed entry to the real store. A seat that even a freshly issued token could not cover (its timeout
/// plus one call reaches the layout's token lifetime) is not renewed for (`seat-longer-than-token-lifetime`), and
/// the life check refuses it once, naming that; the window's margin is not part of that cutoff.
pub fn refresh_ahead(request: &RefreshRequest<'_>, options: &RefreshOptions<'_>) -> RefreshOutcome {
    let source = request.credential_source;
    let (Some(layout), Some(home)) = (
        credential_layout(source),
        credential_home(&source.home, request.home_dir),
    ) else {
        return outcome("skipped", "unsupported-layout");
    };
    // The copies of this store wait in its own directory; the account lock below stays one per account.
    let Some(account_dir) = credential_store_dir(
        request.runtime_dir,
        request.provider,
        request.account_id,
        source.cli.as_deref(),
    ) else {
        return outcome("skipped", "unsupported-layout");
    };
    let now = options.now;
    let base_threshold = options
        .threshold_ms
        .unwrap_or_else(|| default_refresh_ahead_threshold_ms(options.probe_timeout_ms as f64));
    let seat = options.seat_timeout_ms.filter(|t| t.is_finite());
    let threshold = seat.map_or(base_threshold, |seat| {
        base_threshold.max(seat + options.probe_timeout_ms as f64 + SEAT_RENEWAL_MARGIN_MS)
    });
    // A seat that even a token issued at the end of one renewal call could not cover: renewing cannot admit it.
    let seat_outlives_any_token = seat
        .zip(layout.token_lifetime_ms())
        .is_some_and(|(seat, lifetime)| seat + options.probe_timeout_ms as f64 >= lifetime);
    let lock_wait = options
        .lock_wait_ms
        .unwrap_or(options.probe_timeout_ms + LOCK_MARGIN_MS);
    let in_window = |due: f64| due - now() < threshold;

    // Only the dispatched provider's entry counts, both for the window and for "was it renewed".
    let before = match layout.read(&home, false, options.sqlite) {
        Ok(read) => read,
        Err(code) => return outcome("skipped", code),
    };
    let before_entry = match select_provider_entry(&before.entries, request.provider) {
        Ok(entry) => entry.clone(),
        Err(code) => {
            // Nothing is renewed here, but a copy kept earlier may be identifiable by now.
            if has_leftovers(&account_dir) {
                if let Ok(_held) = options.locks.acquire(
                    request.runtime_dir,
                    request.provider,
                    request.account_id,
                    lock_wait,
                ) {
                    apply_leftovers(
                        &account_dir,
                        layout.name(),
                        request.provider,
                        &home,
                        now(),
                        options.sqlite,
                    );
                }
            }
            return outcome("skipped", code);
        }
    };
    let homes = super::credential_write_back_target(
        request.provider,
        request.account_id,
        source,
        request.runtime_dir,
        request.home_dir,
    )
    .map(|target| options.live_seat_homes.homes(&target))
    .unwrap_or_default();
    // A copy renewed in a pane may hold the only good pair even while the source still looks fresh; a live home older
    // than the store is brought up to it, which needs the lock.
    if !in_window(before_entry.due_ms)
        && !has_leftovers(&account_dir)
        && !homes_older_than_store(
            layout,
            request.provider,
            &home,
            &homes,
            now(),
            options.sqlite,
        )
    {
        return outcome("fresh", "outside-window");
    }
    let Ok(lock) = options.locks.acquire(
        request.runtime_dir,
        request.provider,
        request.account_id,
        lock_wait,
    ) else {
        return outcome("skipped", "lock-busy");
    };
    let mut result = refresh_under_lock(&UnderLock {
        request,
        options,
        layout,
        home: &home,
        account_dir: &account_dir,
        homes: &homes,
        lock: lock.as_ref(),
        base_threshold,
        threshold,
        seat_outlives_any_token,
    });
    if layout.seat_must_not_refresh() {
        let left_behind =
            push_store_into_homes(layout, request, &home, &homes, now(), options.sqlite);
        if !left_behind.is_empty() {
            let items: Vec<String> = left_behind
                .iter()
                .map(|(seat, code)| format!("{seat} ({code})"))
                .collect();
            result.reason = format!("{} left-behind: {}", result.reason, items.join(", "));
            result.left_behind = left_behind;
        }
    }
    result
}

/// Whether some live home holds an older login of the provider than the store: the lock-free check that decides if
/// the push needs the account lock.
fn homes_older_than_store(
    layout: Layout,
    provider: &str,
    home: &Path,
    homes: &[PathBuf],
    now: f64,
    sqlite: &dyn SqliteAdapter,
) -> bool {
    if !layout.seat_must_not_refresh() {
        return false;
    }
    // The store is ours and is read plainly; a home is pane-controlled and is judged only once it has passed the
    // agent-file door, so a pane's FIFO, symlink or oversized file is never read here.
    let Ok(store) = layout.read(home, false, sqlite) else {
        return false;
    };
    let Ok(held) = select_provider_entry(&store.entries, provider) else {
        return false;
    };
    homes.iter().any(|dir| {
        let Ok(read) = layout.read(dir, true, sqlite) else {
            return false;
        };
        read.entries.iter().any(|e| {
            e.key == held.key && is_replacement(held, e.expires_ms, e.refresh.as_deref(), now, true)
        })
    })
}

/// Replace the provider entry of every live home that holds an older login than the store's, through the store's
/// compare-before-write apply, under the account lock the caller holds. A home whose own login is later is left
/// alone; a home that cannot be read or written (a vanished one is never recreated) is named in the returned list
/// with the reason.
fn push_store_into_homes(
    layout: Layout,
    request: &RefreshRequest<'_>,
    home: &Path,
    homes: &[PathBuf],
    now: f64,
    sqlite: &dyn SqliteAdapter,
) -> Vec<(String, String)> {
    let mut left_behind = Vec::new();
    for dir in homes {
        if same_account(layout, request.provider, home, dir, sqlite) == Some(false) {
            continue;
        }
        let desc = || {
            crate::confinement::cleanup::read_attempt_home_record(dir, None, None)
                .and_then(|r| r.get("runDir").and_then(Value::as_str).map(str::to_owned))
                .unwrap_or_else(|| dir.to_string_lossy().into_owned())
        };
        // A home is pane-controlled: it passes the agent-file door before the apply reads it.
        if let Err(code) = layout.read(dir, true, sqlite) {
            left_behind.push((desc(), code.to_string()));
            continue;
        }
        match apply_renewed_credential(&ApplyRequest {
            layout_name: layout.name(),
            source_home: dir,
            copy_home: home,
            provider: Some(request.provider),
            require_future: true,
            now,
            sqlite,
        }) {
            Ok(ApplyOutcome::Applied(_) | ApplyOutcome::Unchanged) => {}
            Ok(ApplyOutcome::ApplyDeferred(code)) => left_behind.push((desc(), code)),
            Ok(ApplyOutcome::Unreadable(code)) => left_behind.push((desc(), code.to_string())),
            Err(err) => left_behind.push((desc(), err)),
        }
    }
    left_behind
}

struct UnderLock<'a> {
    request: &'a RefreshRequest<'a>,
    options: &'a RefreshOptions<'a>,
    layout: Layout,
    home: &'a Path,
    account_dir: &'a Path,
    homes: &'a [PathBuf],
    lock: &'a dyn AccountLockGuard,
    base_threshold: f64,
    threshold: f64,
    seat_outlives_any_token: bool,
}

/// The renewal itself, with the account lock held: take a live seat's newer login, apply staged copies, and renew in
/// scratch when the window says so.
fn refresh_under_lock(args: &UnderLock<'_>) -> RefreshOutcome {
    let UnderLock {
        request,
        options,
        layout,
        home,
        account_dir,
        homes,
        lock,
        base_threshold,
        threshold,
        seat_outlives_any_token,
    } = *args;
    let (home, account_dir, now) = (home.to_path_buf(), account_dir.to_path_buf(), options.now);
    let in_window = |due: f64| due - now() < threshold;
    let taken = !homes.is_empty()
        && take_live_seat_login(&account_dir, layout, request, &home, homes, lock, options);
    apply_agent_copies(&account_dir, layout, request, &home, lock, options);
    apply_leftovers(
        &account_dir,
        layout.name(),
        request.provider,
        &home,
        now(),
        options.sqlite,
    );
    let current = match layout.read(&home, false, options.sqlite) {
        Ok(read) => read,
        Err(code) => return outcome("skipped", code),
    };
    let entry = match select_provider_entry(&current.entries, request.provider) {
        Ok(entry) => entry,
        Err(code) => return outcome("skipped", code),
    };
    if !in_window(entry.due_ms) {
        return if taken {
            outcome("renewed", "live-seat")
        } else {
            outcome("fresh", "outside-window")
        };
    }
    // A running seat that shares the store's refresh token owns its renewal only while the token has more than the
    // base threshold_ms left; below that, fall through to the existing cooldown check and renew_in_scratch.
    let sharing_seats: Vec<PathBuf> = homes
        .iter()
        .filter(|dir| {
            seat_shares_refresh(
                layout,
                dir,
                &entry.key,
                entry.refresh.as_deref(),
                options.sqlite,
            )
        })
        .cloned()
        .collect();
    if !sharing_seats.is_empty() && entry.expires_ms - now() > base_threshold {
        let owner = read_renewal_owner(&account_dir).map(|o| o.seat);
        return outcome_with_owner("skipped", "live-seat-owns-renewal", owner);
    }
    // A renewal could not make this seat's life check pass, and every start would spend another one.
    if seat_outlives_any_token {
        return outcome("skipped", "seat-longer-than-token-lifetime");
    }
    if in_cooldown(&account_dir, options.cooldown_ms, now()) {
        return outcome("cooldown", "recent-failure");
    }
    renew_in_scratch(&RenewInScratchArgs {
        layout,
        request,
        home: &home,
        account_dir: &account_dir,
        key: &entry.key,
        lock,
        options,
    })
}

/// Says once, numbers only, when a renewal fgOS made got a shorter token than the layout's assumed lifetime, so a
/// provider change cannot quietly make the seat check admit seats their token cannot cover.
fn report_lifetime_shortfall(
    layout: Layout,
    provider: &str,
    home: &Path,
    renewed_at: f64,
    sqlite: &dyn SqliteAdapter,
) {
    let Ok(read) = layout.read(home, false, sqlite) else {
        return;
    };
    let Ok(entry) = select_provider_entry(&read.entries, provider) else {
        return;
    };
    let (Some(observed), Some(assumed)) = (
        layout.observed_lifetime_shortfall(entry.expires_ms, renewed_at),
        layout.token_lifetime_ms(),
    ) else {
        return;
    };
    if !LIFETIME_SHORTFALL_REPORTED.swap(true, Ordering::Relaxed) {
        eprintln!(
            "fgos: credential refresh-ahead: a renewed {} access token lives {} min, shorter than the {} min the seat check assumes",
            layout.name(),
            (observed / 60_000.0).round(),
            (assumed / 60_000.0).round()
        );
    }
}

struct RenewInScratchArgs<'a> {
    layout: Layout,
    request: &'a RefreshRequest<'a>,
    home: &'a Path,
    account_dir: &'a Path,
    key: &'a str,
    lock: &'a dyn AccountLockGuard,
    options: &'a RefreshOptions<'a>,
}

fn renew_in_scratch(args: &RenewInScratchArgs<'_>) -> RefreshOutcome {
    let (layout, request, home, account_dir, key, lock, options) = (
        args.layout,
        args.request,
        args.home,
        args.account_dir,
        args.key,
        args.lock,
        args.options,
    );
    let (now, sqlite, source) = (options.now, options.sqlite, request.credential_source);
    // The name a kept scratch copy moves to is drawn before any token is spent: without it nothing is renewed.
    let Ok(kept_suffix) = random_hex() else {
        return outcome("failed", "unexpected-error");
    };
    let scratch = account_dir.join(format!(
        "{SCRATCH_PREFIX}{}-{}",
        std::process::id(),
        now() as i64
    ));
    let files: Vec<String> = if source.kind == "codex-home" {
        layout.files().iter().map(|f| (*f).to_owned()).collect()
    } else {
        source.files.clone()
    };
    let prepared = make_dir(&scratch, true)
        .map_err(|_| ())
        .and_then(|()| {
            copy_credential_files(
                &scratch,
                home,
                &files,
                &CopyOptions {
                    sqlite,
                    skip_missing: false,
                },
            )
            .map_err(|_| ())
        })
        .and_then(|_| {
            layout
                .mark_due(&scratch, &[key.to_owned()], now(), sqlite)
                .map_err(|_| ())
        });
    if prepared.is_err() {
        remove_all(&scratch);
        return outcome("failed", "scratch-copy-failed");
    }
    // The call holds the account lock with this holder: if this process dies mid-call, nobody else redeems the same
    // single-use refresh token until the call has ended too.
    let renewed_at = now();
    let probe_ok = match options.probe.run(
        &ProbeRequest {
            source,
            home: &scratch,
            no_tools: false,
            timeout_ms: options.probe_timeout_ms,
        },
        lock,
    ) {
        ProbeRun::Ran { ok } => ok,
        ProbeRun::NoProbe => false,
    };
    // Applied even when the call was judged a failure: a call killed at its time limit may already have redeemed the
    // refresh token, and the scratch copy then holds the only good pair.
    let apply = ApplyRequest {
        layout_name: layout.name(),
        source_home: home,
        copy_home: &scratch,
        provider: Some(request.provider),
        require_future: true,
        now: now(),
        sqlite,
    };
    let applied = match apply_renewed_credential(&apply) {
        Ok(applied) => applied,
        // The scratch copy may be the only good pair: it stays for the next holder of the lock.
        Err(_) => return outcome("failed", "apply-failed"),
    };
    match applied {
        ApplyOutcome::ApplyDeferred(_) => {
            // The source could not say whether the copy is newer: it may hold the only good pair, so it moves to the
            // pending copies and the next holder of the account lock decides.
            let pending = account_dir.join(PENDING_DIR);
            if make_dir(&pending, true).is_ok()
                && fs::rename(
                    &scratch,
                    pending.join(pending_name(now(), None, &kept_suffix)),
                )
                .is_ok()
            {
                cap_pending_copies(account_dir, layout, sqlite);
            }
            record_failure(account_dir, "apply-deferred", now());
            outcome("failed", "apply-deferred")
        }
        ApplyOutcome::Unreadable("unreadable-json") => {
            // The CLI's store write was cut off (pi truncates and rewrites its file in place): the half-written file
            // may hold part of a renewed login, so it is kept for hand recovery, outside the copies that are applied
            // or dropped automatically, and reported by `fgos doctor`.
            let torn = account_dir.join(TORN_DIR);
            if make_dir(&torn, true).is_ok() {
                let _ = fs::rename(&scratch, torn.join(pending_name(now(), None, &kept_suffix)));
            }
            record_failure(account_dir, "torn-copy", now());
            outcome("failed", "torn-copy-kept")
        }
        other => {
            remove_all(&scratch);
            if matches!(other, ApplyOutcome::Applied(_)) {
                clear_failure(account_dir);
                let _ = record_renewal_owner(account_dir, "fgOS refresh-ahead", now());
                report_lifetime_shortfall(layout, request.provider, home, renewed_at, sqlite);
                return RefreshOutcome {
                    status: "renewed",
                    reason: "applied".to_string(),
                    owner: Some("fgOS refresh-ahead".to_string()),
                    left_behind: Vec::new(),
                };
            }
            let reason = if probe_ok {
                "not-renewed"
            } else {
                "probe-failed"
            };
            record_failure(account_dir, reason, now());
            outcome("failed", reason)
        }
    }
}

// ------------------------------------------------------------------------------------------ live seats

/// Take the newest valid login a seat that still runs holds for this store, under the account lock the caller holds.
/// A candidate counts only when it is newer than the store's entry (strictly later expiry, another refresh token),
/// its access token is still ahead and it names no other account. The newest is proven before it is installed: the
/// probe runs on an isolated copy of its login, given no tools, and only a call that succeeds, or that renewed the
/// copy, installs the copy through the store's compare-before-write apply. A call that renewed the copy but cannot be
/// applied yet leaves it among the pending copies. Never cools the account. Returns whether the store now holds the
/// seat's login.
fn take_live_seat_login(
    account_dir: &Path,
    layout: Layout,
    request: &RefreshRequest<'_>,
    home: &Path,
    homes: &[PathBuf],
    lock: &dyn AccountLockGuard,
    options: &RefreshOptions<'_>,
) -> bool {
    let (now, sqlite, provider) = (options.now, options.sqlite, request.provider);
    let Some(key) = layout.read(home, false, sqlite).ok().and_then(|read| {
        select_provider_entry(&read.entries, provider)
            .ok()
            .map(|e| e.key.clone())
    }) else {
        return false;
    };
    let entry_in = |dir: &Path| {
        layout
            .read(dir, true, sqlite)
            .ok()
            .and_then(|read| read.entries.into_iter().find(|e| e.key == key))
    };
    let mut best: Option<(&PathBuf, f64)> = None;
    for dir in homes {
        let Some(entry) = entry_in(dir) else {
            continue;
        };
        // A login near its own expiry is left to its seat, which renews it; the next refresh-ahead takes the newer pair.
        if entry.expires_ms - now() <= options.probe_timeout_ms as f64 + LIVE_SEAT_LIFE_MARGIN_MS
            || judge_copy(layout, provider, home, dir, now(), sqlite) != Verdict::Newer
            || same_account(layout, provider, home, dir, sqlite) == Some(false)
        {
            continue;
        }
        if best.is_none_or(|(_, expires)| entry.expires_ms > expires) {
            best = Some((dir, entry.expires_ms));
        }
    }
    let Some((seat, _)) = best else {
        return false;
    };
    // A staging name under pending/: a runner killed during the call leaves the copy where the sweep finds it.
    let (Ok(probe_suffix), Ok(kept_suffix)) = (random_hex(), random_hex()) else {
        return false;
    };
    let pending = account_dir.join(PENDING_DIR);
    let probe_home = pending.join(format!(".tmp-{}-{probe_suffix}", std::process::id()));
    let taken = (|| {
        make_dir(&pending, true).ok()?;
        isolate_login(layout, seat, &probe_home, sqlite).ok()?;
        let before = entry_in(&probe_home).and_then(|e| e.refresh);
        let ok = match options.probe.run(
            &ProbeRequest {
                source: request.credential_source,
                home: &probe_home,
                no_tools: true,
                timeout_ms: options.probe_timeout_ms,
            },
            lock,
        ) {
            ProbeRun::Ran { ok } => ok,
            ProbeRun::NoProbe => return None,
        };
        let renewed = entry_in(&probe_home).and_then(|e| e.refresh) != before;
        if !ok && !renewed {
            return None;
        }
        let applied = apply_renewed_credential(&ApplyRequest {
            layout_name: layout.name(),
            source_home: home,
            copy_home: &probe_home,
            provider: Some(provider),
            require_future: true,
            now: now(),
            sqlite,
        })
        .ok()?;
        match applied {
            ApplyOutcome::Applied(_) => Some(()),
            ApplyOutcome::ApplyDeferred(_) if renewed => {
                let _ = fs::rename(
                    &probe_home,
                    pending.join(pending_name(now(), None, &kept_suffix)),
                );
                None
            }
            _ => None,
        }
    })()
    .is_some();
    remove_all(&probe_home);
    if taken {
        clear_failure(account_dir);
        let seat_desc = crate::confinement::cleanup::read_attempt_home_record(seat, None, None)
            .and_then(|r| r.get("runDir").and_then(Value::as_str).map(str::to_owned))
            .unwrap_or_else(|| seat.to_string_lossy().into_owned());
        let _ = record_renewal_owner(account_dir, &seat_desc, now());
    }
    taken
}

/// A refresh token as a digest, so two stores are compared without holding the value side by side; never printed.
fn refresh_digest(refresh: Option<&str>) -> Option<[u8; 32]> {
    use sha2::{Digest, Sha256};
    refresh.map(|r| Sha256::digest(r.as_bytes()).into())
}

fn seat_shares_refresh(
    layout: Layout,
    dir: &Path,
    key: &str,
    refresh: Option<&str>,
    sqlite: &dyn SqliteAdapter,
) -> bool {
    let Some(own) = refresh_digest(refresh) else {
        return false;
    };
    layout
        .read(dir, true, sqlite)
        .ok()
        .and_then(|read| read.entries.into_iter().find(|e| e.key == key))
        .and_then(|e| refresh_digest(e.refresh.as_deref()))
        == Some(own)
}

// ------------------------------------------------------------------------------------------ probe gate

// Whether the copy's login is the source's account by the provider-signed claim of each: true or false, `None` when
// either names none.
fn same_account(
    layout: Layout,
    provider: &str,
    source_home: &Path,
    copy_home: &Path,
    sqlite: &dyn SqliteAdapter,
) -> Option<bool> {
    let (source, copy) = (
        layout.read(source_home, false, sqlite).ok()?,
        layout.read(copy_home, true, sqlite).ok()?,
    );
    let selected = select_provider_entry(&source.entries, provider).ok()?;
    let want = layout.identity(selected)?;
    let got = layout.identity(copy.entries.iter().find(|e| e.key == selected.key)?)?;
    Some(want == got)
}

fn drop_copy(dir: &Path) {
    remove_all(dir);
}

fn count_agent_try(dir: &Path) -> u32 {
    let file = dir.join(TRIES_FILE);
    let tries: u32 = fs::read_to_string(&file)
        .ok()
        .and_then(|t| t.trim().parse().ok())
        .unwrap_or(0);
    if write_plain(&file, (tries + 1).to_string().as_bytes()).is_err() {
        return AGENT_COPY_TRIES;
    }
    tries + 1
}

fn move_to_torn(account_dir: &Path, dir: &Path, at: f64) {
    // Without a name the copy stays where it is for the next holder; it is never dropped for want of one.
    let Ok(suffix) = random_hex() else {
        return;
    };
    let torn = account_dir.join(TORN_DIR);
    if make_dir(&torn, true).is_err()
        || fs::rename(
            dir,
            torn.join(pending_name(at, Some(AGENT_ORIGIN), &suffix)),
        )
        .is_err()
    {
        drop_copy(dir);
    }
}

fn refuse_copy(dir: &Path) {
    drop_copy(dir);
    eprintln!("fgos: credential-copy-refused (account-mismatch)");
}

// What the probe CLI is given of a copy: its login file alone, and for omp a fresh database that holds only the
// `auth_credentials` rows, never the agent's other tables or settings.
fn isolate_login(
    layout: Layout,
    from: &Path,
    to: &Path,
    sqlite: &dyn SqliteAdapter,
) -> Result<(), ()> {
    make_dir(to, false).map_err(|_| ())?;
    if layout == Layout::OmpAgentDb {
        sqlite
            .isolate_login(&from.join("agent.db"), &to.join("agent.db"))
            .map_err(|_| ())?;
        return set_mode(&to.join("agent.db"), 0o600).map_err(|_| ());
    }
    for name in layout.files() {
        let target = to.join(name);
        if let Some(parent) = target.parent() {
            make_dir(parent, true)
                .or_else(|e| if parent.is_dir() { Ok(()) } else { Err(e) })
                .map_err(|_| ())?;
        }
        let bytes = read_agent_file(&from.join(name), MAX_COPY_FILE_BYTES).map_err(|_| ())?;
        create_new(&target, &bytes).map_err(|_| ())?;
    }
    Ok(())
}

/// Apply the copies staged from agents' private homes, under the account lock the caller holds. A copy the source
/// proves no newer goes; one whose token names another account goes unapplied; one that names no account, or that
/// the source cannot judge, stays for the owner. Any other copy is proven by a renewal: an isolated copy of its login
/// is marked due and the credential probe runs on it (given no tools), so the CLI redeems the copy's own refresh
/// token. Only when that returns a new pair whose token names the leased account is the renewed pair applied; a pair
/// of another account is dropped, and a copy whose calls renew nothing is set aside under `torn/` after
/// `AGENT_COPY_TRIES` calls, never cooling the account.
fn apply_agent_copies(
    account_dir: &Path,
    layout: Layout,
    request: &RefreshRequest<'_>,
    home: &Path,
    lock: &dyn AccountLockGuard,
    options: &RefreshOptions<'_>,
) {
    let (now, sqlite, provider) = (options.now, options.sqlite, request.provider);
    for dir in list_leftovers(account_dir)
        .into_iter()
        .filter(|d| is_agent_copy(d))
    {
        if dir.join(SPENT_FILE).exists() {
            drop_copy(&dir);
            eprintln!("fgos: credential-copy-dropped (spent by a renewal that did not finish)");
            continue;
        }
        match judge_copy(layout, provider, home, &dir, now(), sqlite) {
            Verdict::NotNewer => {
                drop_copy(&dir);
                continue;
            }
            Verdict::Undetermined => continue,
            Verdict::Newer => {}
        }
        match same_account(layout, provider, home, &dir, sqlite) {
            Some(false) => {
                refuse_copy(&dir);
                continue;
            }
            None => continue,
            Some(true) => {}
        }
        if in_cooldown(account_dir, options.cooldown_ms, now()) {
            continue;
        }
        // A staging name under pending/: a runner killed after the CLI spent the copy's refresh token leaves the
        // renewed pair where the sweep and doctor find it.
        // Both names are drawn before the call: a renewed pair is never left without a place to go.
        let (Ok(probe_suffix), Ok(deferred_suffix)) = (random_hex(), random_hex()) else {
            continue;
        };
        let probe_home = account_dir
            .join(PENDING_DIR)
            .join(format!(".tmp-{}-{probe_suffix}", std::process::id()));
        let mut called = false;
        let gate = gate_one_copy(
            &dir,
            &probe_home,
            layout,
            request,
            home,
            lock,
            options,
            &deferred_suffix,
            &mut called,
        );
        if gate.is_err() && !called && count_agent_try(&dir) >= AGENT_COPY_TRIES {
            // Before the call a copy that cannot be prepared counts as a try like one that renews nothing; after it,
            // the spent mark stays and the next holder drops the copy.
            move_to_torn(account_dir, &dir, now());
        }
        drop_copy(&probe_home);
    }
}

#[allow(clippy::too_many_arguments)]
fn gate_one_copy(
    dir: &Path,
    probe_home: &PathBuf,
    layout: Layout,
    request: &RefreshRequest<'_>,
    home: &Path,
    lock: &dyn AccountLockGuard,
    options: &RefreshOptions<'_>,
    deferred_suffix: &str,
    called: &mut bool,
) -> Result<(), ()> {
    let (now, sqlite, provider) = (options.now, options.sqlite, request.provider);
    let account_dir = credential_store_dir(
        request.runtime_dir,
        provider,
        request.account_id,
        request.credential_source.cli.as_deref(),
    )
    .ok_or(())?;
    let source = layout.read(home, false, sqlite).map_err(|_| ())?;
    let key = select_provider_entry(&source.entries, provider)
        .map_err(|_| ())?
        .key
        .clone();
    let refresh_in = |at: &Path| {
        layout
            .read(at, true, sqlite)
            .ok()
            .and_then(|r| r.entries.into_iter().find(|e| e.key == key))
            .and_then(|e| e.refresh)
    };
    isolate_login(layout, dir, probe_home, sqlite)?;
    let spent = refresh_in(probe_home);
    layout
        .mark_due(probe_home, std::slice::from_ref(&key), now(), sqlite)
        .map_err(|_| ())?;
    // Only the renewal is wanted: the call is given no tools.
    write_plain(&dir.join(SPENT_FILE), b"").map_err(|_| ())?;
    *called = true;
    options.probe.run(
        &ProbeRequest {
            source: request.credential_source,
            home: probe_home,
            no_tools: true,
            timeout_ms: options.probe_timeout_ms,
        },
        lock,
    );
    let renewed = refresh_in(probe_home);
    if renewed.is_none() || renewed == spent {
        let _ = fs::remove_file(dir.join(SPENT_FILE));
        // Never the account's cooldown: an agent's copy must not stop the account's own renewal. After
        // AGENT_COPY_TRIES calls that renew nothing it goes to torn/, for the owner, and is not called again.
        if count_agent_try(dir) >= AGENT_COPY_TRIES {
            move_to_torn(&account_dir, dir, now());
        }
        return Ok(());
    }
    // The copy's refresh token is spent now: the renewed pair is all that is left of it.
    let proven = same_account(layout, provider, home, probe_home, sqlite);
    if proven == Some(false) {
        refuse_copy(dir);
        return Ok(());
    }
    let mut deferred = true;
    if proven == Some(true) {
        let apply = ApplyRequest {
            layout_name: layout.name(),
            source_home: home,
            copy_home: probe_home,
            provider: Some(provider),
            require_future: true,
            now: now(),
            sqlite,
        };
        deferred = !matches!(
            apply_renewed_credential(&apply),
            Ok(ApplyOutcome::Applied(_) | ApplyOutcome::Unchanged | ApplyOutcome::Unreadable(_))
        );
    }
    if deferred {
        fs::rename(
            probe_home,
            account_dir.join(PENDING_DIR).join(pending_name(
                now(),
                if proven == Some(true) {
                    None
                } else {
                    Some(AGENT_ORIGIN)
                },
                deferred_suffix,
            )),
        )
        .map_err(|_| ())?;
    }
    drop_copy(dir);
    Ok(())
}
