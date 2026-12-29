//! Stage 2: (policy, peers, walk, accountView, launchView) -> Ranked. Pure.
//! Candidates name executor, invocation, model, effort, pool and accounts.
//! Effort comes from the cell or an override, never from rigor.

use crate::model::*;
use crate::tier::{Effort, Rigor};

/// One pre-filter candidate: an executor with one cell entry.
struct Cand<'a> {
    executor: String,
    facts: &'a ExecutorFacts,
    pin: Option<String>,
    invocation: Option<String>,
    source: String,
    from_override: bool,
    entry: Option<CellEntry>,
    leases: bool,
    mechanism: Mechanism,
}

impl Cand<'_> {
    fn family(&self) -> &str {
        &self.facts.family
    }

    fn pool(&self) -> Option<String> {
        self.leases.then(|| {
            self.entry
                .as_ref()
                .and_then(|e| e.pool.clone())
                .unwrap_or_else(|| self.facts.family.clone())
        })
    }

    fn model(&self) -> Option<String> {
        self.entry.as_ref().map(|e| e.model.clone())
    }

    fn matches(&self, id: &Identity) -> bool {
        id.executor == self.executor
            && id.invocation == self.invocation
            && id.pool == self.pool()
            && id.model == self.model()
    }
}

struct Base {
    name: String,
    invocation: Option<String>,
    source: String,
    from_override: bool,
}

struct Run {
    survivors: Vec<Candidate>,
    refusal: Option<Refusal>,
    skipped: Vec<Skip>,
    moved_by: Vec<String>,
    shared_with: Vec<String>,
    independent_of: Vec<PeerRef>,
    fallback_families: Vec<String>,
}

fn label(policy: &Policy) -> String {
    let ask = &policy.ask;
    format!(
        "{}/{}",
        ask.label.as_deref().unwrap_or(&ask.capability),
        ask.seat
    )
}

pub fn rank(
    policy: &Policy,
    peers: &[Peer],
    walk: &Walk,
    accounts: &AccountView,
    launch: &LaunchView,
    now: u64,
) -> Ranked {
    let ask = &policy.ask;
    // The unit's own preference goes first; a seat `prefer` entry it already names is not listed
    // twice, and a bare executor id covers every entry of that executor.
    let mut prefer_bases: Vec<Base> = Vec::new();
    for p in &ask.unit_prefer {
        let (name, invocation) = (p.executor(), p.invocation());
        if !prefer_bases
            .iter()
            .any(|b| b.name == name && b.invocation.as_deref() == invocation)
        {
            prefer_bases.push(Base {
                name: name.to_string(),
                invocation: invocation.map(str::to_string),
                source: "unit-prefer".to_string(),
                from_override: false,
            });
        }
    }
    let bare: Vec<String> = prefer_bases
        .iter()
        .filter(|b| b.invocation.is_none())
        .map(|b| b.name.clone())
        .collect();
    for p in &policy.prefer {
        let (name, invocation) = (p.executor(), p.invocation());
        if bare.iter().any(|b| b == name)
            || prefer_bases
                .iter()
                .any(|b| b.name == name && b.invocation.as_deref() == invocation)
        {
            continue;
        }
        prefer_bases.push(Base {
            name: name.to_string(),
            invocation: invocation.map(str::to_string),
            source: policy.prefer_source.clone(),
            from_override: false,
        });
    }

    let override_ = ask.override_.as_ref();
    let override_base = override_.and_then(|o| {
        o.executor.as_ref().map(|name| Base {
            name: name.clone(),
            invocation: o.invocation.clone(),
            source: "override".to_string(),
            from_override: true,
        })
    });

    let mut run = match override_base {
        Some(base) => {
            let first = run_bases(policy, vec![base], peers, walk, accounts, launch, now);
            let droppable = override_.is_some_and(|o| o.run_wide)
                && first.survivors.is_empty()
                && first.refusal.as_ref().is_some_and(|r| {
                    matches!(r.reason.as_str(), "pin-unsatisfiable" | "unknown-executor")
                });
            if droppable {
                let mut second =
                    run_bases(policy, prefer_bases, peers, walk, accounts, launch, now);
                if let Some(why) = first.refusal {
                    second.skipped.push(Skip {
                        executor: override_
                            .and_then(|o| o.executor.clone())
                            .unwrap_or_default(),
                        family: String::new(),
                        reason: why.reason,
                        detail: format!("run-wide override skipped for this seat: {}", why.detail),
                        config: None,
                        model: None,
                        pool: None,
                    });
                }
                second
            } else {
                first
            }
        }
        None => run_bases(policy, prefer_bases, peers, walk, accounts, launch, now),
    };

    if run.survivors.is_empty() && run.refusal.is_none() {
        run.refusal = Some(Refusal::new(
            "no-candidate",
            format!(
                "{}: no candidate executor for capability \"{}\" role \"{}\"",
                label(policy),
                ask.capability,
                ask.role.name()
            ),
        ));
    }
    Ranked {
        candidates: run.survivors,
        skipped: run.skipped,
        moved_by: run.moved_by,
        shared_with: run.shared_with,
        independent_of: run.independent_of,
        fallback_families: run.fallback_families,
        refusal: run.refusal,
    }
}

fn run_bases(
    policy: &Policy,
    bases: Vec<Base>,
    peers: &[Peer],
    walk: &Walk,
    accounts: &AccountView,
    launch: &LaunchView,
    now: u64,
) -> Run {
    let ask = &policy.ask;
    let configured = bases.len();
    let mut run = Run {
        survivors: Vec::new(),
        refusal: None,
        skipped: Vec::new(),
        moved_by: Vec::new(),
        shared_with: Vec::new(),
        independent_of: Vec::new(),
        fallback_families: Vec::new(),
    };
    let refuse = |run: &mut Run, mut refusal: Refusal| {
        refusal.configured = configured;
        run.refusal = Some(refusal);
    };

    // Resolve executors; a seat whose candidates are all tools is not an agent seat.
    let mut resolved: Vec<(&Base, &String, &ExecutorFacts)> = Vec::new();
    let mut last_unknown = None;
    for base in &bases {
        match launch.find(&base.name) {
            Some((id, facts)) => resolved.push((base, id, facts)),
            None => {
                last_unknown = Some(Refusal::new(
                    "unknown-executor",
                    format!(
                        "{}: executor \"{}\" is not registered",
                        label(policy),
                        base.name
                    ),
                ));
            }
        }
    }
    if !resolved.is_empty()
        && last_unknown.is_none()
        && resolved
            .iter()
            .all(|(_, _, f)| f.kind == ExecutorKind::Tool)
    {
        refuse(
            &mut run,
            Refusal::new(
                "not-an-agent-seat",
                format!(
                    "{}: every candidate is a tool executor; Seat Binding chooses agent seats only",
                    label(policy)
                ),
            ),
        );
        return run;
    }

    // Candidates: one per cell entry for a seat that leases an account; a family with no cell is dropped.
    let mut cands: Vec<Cand> = Vec::new();
    let mut dropped_for_cell = false;
    for (base, id, facts) in resolved {
        if facts.kind == ExecutorKind::Tool {
            run.skipped.push(skip(
                id,
                facts,
                "not-an-agent-seat",
                "a tool executor serves no agent seat".into(),
                None,
            ));
            continue;
        }
        let mechanism = if ask.posture.force_out_of_process {
            Mechanism::OutOfProcess
        } else {
            facts.mechanism
        };
        let leases = mechanism == Mechanism::OutOfProcess;
        let invocation = base
            .invocation
            .clone()
            .or_else(|| facts.default_invocation.clone());
        let cell = policy.cells.get(&facts.family);
        let make = |entry: Option<CellEntry>| Cand {
            executor: id.clone(),
            facts,
            pin: base.invocation.clone(),
            invocation: invocation.clone(),
            source: base.source.clone(),
            from_override: base.from_override,
            entry,
            leases,
            mechanism,
        };
        match (leases, cell) {
            (true, None) => {
                dropped_for_cell = true;
                run.skipped.push(skip(
                    id,
                    facts,
                    "tier-cell-missing",
                    format!(
                        "family \"{}\" has no cell at {}",
                        facts.family,
                        policy.tier.name()
                    ),
                    Some(format!(
                        "modelPolicies.{}.{}",
                        facts.family,
                        policy.tier.name()
                    )),
                ));
            }
            (true, Some(entries)) => cands.extend(entries.iter().cloned().map(|e| make(Some(e)))),
            (false, cell) => cands.push(make(cell.and_then(|e| e.first().cloned()))),
        }
    }
    if cands.is_empty() {
        let refusal = if dropped_for_cell {
            let mut r = Refusal::new(
                "tier-cell-missing",
                format!(
                    "{} {} — no allowed executor has a cell; change {}, or change the tier (now set by {})",
                    label(policy),
                    policy.tier.name(),
                    policy.prefer_source,
                    policy.tier_source
                ),
            );
            r.config = Some(policy.prefer_source.clone());
            r
        } else {
            last_unknown.unwrap_or_else(|| {
                Refusal::new(
                    "no-candidate",
                    format!("{}: nothing is configured for this seat", label(policy)),
                )
            })
        };
        refuse(&mut run, refusal);
        return run;
    }

    let pin = match override_pin(ask) {
        Ok(pin) => pin,
        Err(refusal) => {
            refuse(&mut run, refusal);
            return run;
        }
    };

    // A pinned account launches through an invocation whose CLI it holds a login for: the transport's
    // choice when it does, else the first invocation that carries the posture and does. Done before the
    // walk, so continuity and tried identities compare the invocation that actually launches. A pinned
    // invocation is never swapped; the pin step below refuses it when its CLI has no login there.
    if let Some((pool, account)) = &pin {
        let held = accounts
            .pools
            .get(pool)
            .and_then(|list| list.iter().find(|a| &a.id == account));
        if let Some(held) = held {
            let holds =
                |inv: &InvocationFacts| inv.cli.as_ref().is_none_or(|cli| held.clis.contains(cli));
            for cand in cands
                .iter_mut()
                .filter(|c| c.pin.is_none() && c.pool().as_deref() == Some(pool.as_str()))
            {
                let facts = cand.facts;
                let current = cand
                    .invocation
                    .as_ref()
                    .and_then(|id| facts.invocations.iter().find(|i| &i.id == id));
                if current.is_none_or(holds) {
                    continue;
                }
                if let Some(other) = facts
                    .invocations
                    .iter()
                    .find(|i| i.carries_posture && holds(i))
                {
                    cand.invocation = Some(other.id.clone());
                }
            }
        }
    }

    // Order: continuity keeps one identity; a walk follows the failed family, then the tier list.
    if let Some(keep) = &walk.continuity {
        // What the config offers before the seat's kept identity narrows it, to say what differs.
        let offered = cands;
        match keep_identity(offered, keep, &walk.tried, ask, policy, &run.skipped) {
            Ok(kept) => cands = kept,
            Err(mut refusal) => {
                refusal.detail = format!("{}: {}", label(policy), refusal.detail);
                refuse(&mut run, refusal);
                return run;
            }
        }
    } else if !walk.tried.is_empty() {
        cands = walk_order(cands, &walk.tried, policy);
    }

    // Independence at this effective rigor.
    let hard_checkers_are_hard = policy.effective_rigor >= Rigor::High;
    let mut hard_names: Vec<&String> = ask.independence.hard.iter().collect();
    let mut soft_names: Vec<&String> = ask.independence.soft.iter().collect();
    if hard_checkers_are_hard {
        hard_names.extend(ask.independence.hard_checkers.iter());
    } else {
        soft_names.extend(ask.independence.hard_checkers.iter());
    }
    let peer_family = |name: &str| -> (String, Option<String>) {
        match peers.iter().find(|p| p.seat == name) {
            Some(p) => (p.family.to_lowercase(), Some(p.seat.clone())),
            None => (name.to_lowercase(), None),
        }
    };
    let hard: Vec<(String, String)> = hard_names
        .iter()
        .map(|n| {
            let (family, seat) = peer_family(n);
            (seat.unwrap_or_else(|| n.to_string()), family)
        })
        .collect();
    run.independent_of = hard
        .iter()
        .map(|(seat, family)| PeerRef {
            seat: seat.clone(),
            family: family.clone(),
        })
        .collect();
    let soft_families: Vec<(String, String)> = soft_names
        .iter()
        .map(|n| {
            let (family, seat) = peer_family(n);
            (seat.unwrap_or_else(|| n.to_string()), family)
        })
        .collect();

    let ctx = Ctx {
        policy,
        walk,
        accounts,
        now,
        hard: &hard,
    };
    let mut survivors: Vec<(Candidate, usize)> = Vec::new();
    let mut natural_first: Option<String> = None;
    let mut last_rejection: Option<Refusal> = None;
    for cand in &cands {
        match judge(&ctx, cand, false) {
            Ok(done) => {
                survivors.push((done, 0));
                if natural_first.is_none() {
                    natural_first = Some(survivors[0].0.executor.clone());
                }
            }
            Err(rejection) => {
                if rejection.reason == "independence-unsatisfiable"
                    && natural_first.is_none()
                    && judge(&ctx, cand, true).is_ok()
                {
                    natural_first = Some(cand.executor.clone());
                }
                let mut out = skip(
                    &cand.executor,
                    cand.facts,
                    &rejection.reason,
                    rejection.detail.clone(),
                    rejection.config.clone(),
                );
                out.model = cand.model();
                out.pool = cand.pool();
                run.skipped.push(out);
                last_rejection = Some(rejection);
            }
        }
    }
    if let (Some(natural), Some((first, _))) = (&natural_first, survivors.first()) {
        if natural != &first.executor {
            run.moved_by.push("independence".to_string());
        }
    }

    // A pinned account applies only to a seat whose first choice is already served by its pool; it
    // never moves a seat to another pool, and any other seat runs unpinned.
    if let Some((pool, account)) = &pin {
        if survivors
            .first()
            .is_some_and(|(c, _)| c.pool.as_deref() == Some(pool))
        {
            survivors.retain(|(c, _)| c.pool.as_deref() == Some(pool));
            let pool_accounts = accounts.pools.get(pool).map(Vec::as_slice).unwrap_or(&[]);
            let held = match pool_accounts.iter().find(|a| &a.id == account) {
                None => {
                    let known: Vec<&str> = pool_accounts.iter().map(|a| a.id.as_str()).collect();
                    let refusal = if known.is_empty() {
                        Refusal::new("account-pin-no-inventory", format!("account \"{pool}/{account}\" cannot be pinned: pool \"{pool}\" has no account list (runner.llmAccounts.{pool} in ~/.fgos/config.json), so it leases no account"))
                    } else {
                        Refusal::new("account-pin-unknown", format!("account \"{pool}/{account}\" does not exist; the accounts of pool \"{pool}\" are: {}", known.join(", ")))
                    };
                    refuse(&mut run, refusal);
                    return run;
                }
                Some(a) if a.disabled => {
                    refuse(&mut run, Refusal::new("account-pin-disabled", format!("account \"{pool}/{account}\" is disabled in the config, so it cannot be pinned")));
                    return run;
                }
                Some(a) => a,
            };
            // A survivor whose launching CLI the account holds no login for cannot run on it (the lease
            // would refuse it after the run exists); none left is a refusal at bind, by name.
            let cli_of = |c: &Candidate| {
                launch
                    .find(&c.executor)
                    .and_then(|(_, f)| {
                        f.invocations
                            .iter()
                            .find(|i| c.invocation.as_ref() == Some(&i.id))
                    })
                    .and_then(|i| i.cli.clone())
            };
            let first = survivors[0].0.executor.clone();
            survivors.retain(|(c, _)| cli_of(c).is_none_or(|cli| held.clis.contains(&cli)));
            if survivors.is_empty() {
                let holds = if held.clis.is_empty() {
                    "none".to_string()
                } else {
                    held.clis.join(", ")
                };
                refuse(&mut run, Refusal::new("account-pin-no-login", format!("account \"{pool}/{account}\" holds no login store for any invocation of executor \"{first}\" that can carry this seat's posture (its login stores: {holds})")));
                return run;
            }
            for (c, _) in &mut survivors {
                c.accounts = vec![account.clone()];
                c.account = Some(account.clone());
            }
        } else if !survivors.is_empty() {
            run.skipped.push(Skip {
                executor: survivors[0].0.executor.clone(),
                family: survivors[0].0.family.clone(),
                reason: "account-pin-other-pool".to_string(),
                detail: format!("account \"{pool}/{account}\" cannot be pinned: the first choice of this seat is not served by pool \"{pool}\""),
                config: None,
                model: None,
                pool: None,
            });
        }
    }

    // Soft spread: the family used by the fewest listed peers first; order breaks ties.
    if !soft_families.is_empty() {
        for (c, use_count) in &mut survivors {
            *use_count = soft_families
                .iter()
                .filter(|(_, f)| f == &c.family.to_lowercase())
                .count();
        }
        let before = survivors.first().map(|(c, _)| c.executor.clone());
        survivors.sort_by_key(|(_, use_count)| *use_count);
        if before != survivors.first().map(|(c, _)| c.executor.clone()) {
            run.moved_by.push("spread".to_string());
        }
        if let Some((chosen, _)) = survivors.first() {
            run.shared_with = soft_families
                .iter()
                .filter(|(_, f)| f == &chosen.family.to_lowercase())
                .map(|(seat, _)| seat.clone())
                .collect();
        }
    }

    run.survivors = survivors.into_iter().map(|(c, _)| c).collect();
    if run.survivors.is_empty() {
        let mut refusal = last_rejection.unwrap_or_else(|| {
            Refusal::new(
                "no-candidate",
                format!("{}: no candidate passed the filters", label(policy)),
            )
        });
        if refusal.reason == "independence-unsatisfiable" {
            refusal.peers = run.independent_of.clone();
        }
        if walk.continuity.is_some() {
            let mut unavailable = Refusal::new(
                "seat-continuity-unavailable",
                format!(
                    "{}: the executor, model and effort this seat kept cannot run now ({})",
                    label(policy),
                    refusal.detail
                ),
            );
            unavailable.config = refusal.config;
            refusal = unavailable;
        }
        refuse(&mut run, refusal);
        return run;
    }

    // What a failure walks to after this seat's first candidate.
    let chosen_family = run.survivors[0].family.clone();
    let allowed: Vec<String> = cands.iter().map(|c| c.family().to_string()).collect();
    run.fallback_families = policy
        .tier_fallback
        .iter()
        .filter(|f| **f != chosen_family && allowed.contains(f))
        .cloned()
        .collect();
    run
}

/// The candidates that are the identity a seat kept, else a refusal naming the first thing that differs.
///
/// The invocation is compared only for a candidate that pins one: an unpinned candidate is launched the way the
/// current surroundings launch it (a herdr pane or a plain process), as every first round is. A candidate that
/// already failed is not tried again: only its account may rotate, and that is a retry (no `tried`), not a walk
/// step.
fn keep_identity<'a>(
    offered: Vec<Cand<'a>>,
    keep: &Identity,
    tried: &[Identity],
    ask: &Ask,
    policy: &Policy,
    skipped: &[Skip],
) -> Result<Vec<Cand<'a>>, Refusal> {
    let unavailable = |detail: String, config: Option<String>| {
        let mut refusal = Refusal::new("seat-continuity-unavailable", detail);
        refusal.config = config;
        refusal
    };
    let cell_line = |c: &Cand| format!("modelPolicies.{}.{}", c.facts.family, policy.tier.name());
    let list = |mut values: Vec<String>| {
        values.sort();
        values.dedup();
        values.join(", ")
    };
    let named = |value: Option<String>| value.unwrap_or_else(|| "none".to_string());
    let effort_of = |c: &Cand| {
        c.entry
            .as_ref()
            .and_then(|e| e.effort)
            .or_else(|| ask.override_.as_ref().and_then(|o| o.effort))
    };

    let (same, others): (Vec<_>, Vec<_>) = offered
        .into_iter()
        .partition(|c| c.executor == keep.executor);
    if same.is_empty() {
        let why = skipped
            .iter()
            .find(|s| s.executor == keep.executor)
            .map(|s| format!(" ({})", s.detail));
        return Err(unavailable(
            format!(
                "executor {}, which this seat kept, is no longer a candidate{}; offered now: {}",
                keep.executor,
                why.unwrap_or_default(),
                named(
                    Some(list(others.iter().map(|c| c.executor.clone()).collect()))
                        .filter(|v| !v.is_empty())
                )
            ),
            Some(policy.prefer_source.clone()),
        ));
    }

    // Each step narrows the same executor by one part of the identity.
    let narrow = |from: Vec<Cand<'a>>,
                  holds: &dyn Fn(&Cand<'a>) -> bool,
                  refusal: &dyn Fn(&[Cand<'a>]) -> Refusal| {
        if from.iter().any(holds) {
            Ok(from.into_iter().filter(|c| holds(c)).collect::<Vec<_>>())
        } else {
            Err(refusal(&from))
        }
    };

    let same = narrow(same, &|c| keep.model == c.model(), &|from| {
        unavailable(
            format!(
                "the model this seat kept, {} of {}, is no longer offered; offered now: {}",
                named(keep.model.clone()),
                keep.executor,
                list(from.iter().map(|c| named(c.model())).collect())
            ),
            from.first().map(cell_line),
        )
    })?;
    let same = narrow(same, &|c| keep.pool == c.pool(), &|from| {
        unavailable(
            format!(
                "the account pool this seat kept, {}, is no longer the pool of {}; offered now: {}",
                named(keep.pool.clone()),
                keep.executor,
                list(from.iter().map(|c| named(c.pool())).collect())
            ),
            from.first().map(cell_line),
        )
    })?;
    let same = narrow(
        same,
        &|c| {
            keep.effort.is_none_or(|e| {
                c.entry.as_ref().and_then(|x| x.effort) == Some(e)
                    || ask.override_.as_ref().and_then(|o| o.effort) == Some(e)
            })
        },
        &|from| {
            unavailable(
                format!(
                    "the effort this seat kept, {}, is no longer offered for {} {}; offered now: {}",
                    named(keep.effort.map(|e| e.name().to_string())),
                    keep.executor,
                    named(keep.model.clone()),
                    list(
                        from.iter()
                            .map(|c| named(effort_of(c).map(|e| e.name().to_string())))
                            .collect()
                    )
                ),
                from.first().map(cell_line),
            )
        },
    )?;
    let same = narrow(
        same,
        &|c| {
            c.pin.is_none()
                || keep
                    .invocation
                    .as_ref()
                    .is_none_or(|i| c.invocation.as_ref() == Some(i))
        },
        &|from| {
            unavailable(
                format!(
                    "the invocation this seat kept, {} of {}, is not the pinned one; pinned now: {}",
                    named(keep.invocation.clone()),
                    keep.executor,
                    list(from.iter().map(|c| named(c.pin.clone())).collect())
                ),
                from.first().map(|c| c.source.clone()),
            )
        },
    )?;
    narrow(
        same,
        &|c| {
            !tried.iter().any(|t| {
                let mut t = t.clone();
                if c.pin.is_none() {
                    t.invocation.clone_from(&c.invocation);
                }
                c.matches(&t)
            })
        },
        &|_| {
            unavailable(
                format!(
                    "the executor and model this seat kept, {} {}, already failed for this seat",
                    keep.executor,
                    named(keep.model.clone())
                ),
                None,
            )
        },
    )
}

fn skip(
    executor: &str,
    facts: &ExecutorFacts,
    reason: &str,
    detail: String,
    config: Option<String>,
) -> Skip {
    Skip {
        executor: executor.to_string(),
        family: facts.family.clone(),
        reason: reason.to_string(),
        detail,
        config,
        model: None,
        pool: None,
    }
}

fn override_pin(ask: &Ask) -> Result<Option<(String, String)>, Refusal> {
    let Some(text) = ask.override_.as_ref().and_then(|o| o.account.as_ref()) else {
        return Ok(None);
    };
    match text.trim().split_once('/') {
        Some((pool, id)) if !pool.is_empty() && !id.is_empty() => Ok(Some((pool.to_string(), id.to_string()))),
        _ => Err(Refusal::new(
            "account-pin-invalid",
            format!("a pinned account must be written pool/account (for example openai/work), got \"{text}\""),
        )),
    }
}

/// After a failure: the rest of the failed family in cell order, then `tierFallback.<tier>`
/// restricted to the seat's own families (a list narrows, never widens); with no list, the
/// rest of the prefer order. Candidates already tried never come back.
fn walk_order<'a>(cands: Vec<Cand<'a>>, tried: &[Identity], policy: &Policy) -> Vec<Cand<'a>> {
    let Some(last) = tried.last() else {
        return cands;
    };
    let last_index = cands.iter().position(|c| c.matches(last));
    let last_family = last_index
        .map(|i| cands[i].family().to_string())
        .or_else(|| {
            cands
                .iter()
                .find(|c| c.executor == last.executor)
                .map(|c| c.family().to_string())
        });
    let mut order: Vec<usize> = Vec::new();
    if let Some(family) = &last_family {
        order.extend((0..cands.len()).filter(|&i| cands[i].family() == family));
    }
    if policy.tier_fallback.is_empty() {
        order.extend(last_index.map_or(0, |i| i + 1)..cands.len());
    } else {
        for family in &policy.tier_fallback {
            order.extend((0..cands.len()).filter(|&i| cands[i].family() == family));
        }
    }
    let mut seen = Vec::new();
    let mut cands: Vec<Option<Cand>> = cands.into_iter().map(Some).collect();
    let mut out = Vec::new();
    for i in order {
        if seen.contains(&i) {
            continue;
        }
        seen.push(i);
        if let Some(c) = cands[i].take() {
            if !tried.iter().any(|t| c.matches(t)) {
                out.push(c);
            }
        }
    }
    out
}

struct Ctx<'a> {
    policy: &'a Policy,
    walk: &'a Walk,
    accounts: &'a AccountView,
    now: u64,
    hard: &'a [(String, String)],
}

fn rejection(reason: &str, detail: String) -> Refusal {
    Refusal::new(reason, detail)
}

/// Accept a candidate or say why it is out. `ignore_independence` finds the pre-filter first choice.
fn judge(ctx: &Ctx, cand: &Cand, ignore_independence: bool) -> Result<Candidate, Refusal> {
    let policy = ctx.policy;
    let ask = &policy.ask;
    let facts = cand.facts;
    let id = &cand.executor;
    let pool = cand.pool();

    if let Some(detail) = &facts.disallowed {
        return Err(rejection(
            "governance",
            format!("governance rejected executor \"{id}\": {detail}"),
        ));
    }
    if let Some(cli) = &facts.missing_cli {
        return Err(rejection(
            "cli-missing",
            format!("executor \"{id}\" runs {cli}, which is not installed on this machine"),
        ));
    }
    if !ask.required_skills.is_empty() {
        let missing: Vec<&String> = ask
            .required_skills
            .iter()
            .filter(|s| !facts.skills.contains(s))
            .collect();
        if !missing.is_empty() {
            return Err(rejection(
                "skills-unavailable",
                format!(
                    "executor \"{id}\" does not declare skills [{}]",
                    missing
                        .iter()
                        .map(|s| s.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ));
        }
    }
    if pool
        .as_ref()
        .is_some_and(|p| ctx.walk.exclude_pools.contains(p))
    {
        return Err(rejection(
            "pool-excluded",
            format!(
                "executor \"{id}\" pool \"{}\" is excluded because its credential just failed",
                pool.clone().unwrap_or_default()
            ),
        ));
    }

    if !ignore_independence && !ctx.hard.is_empty() {
        let family = facts.family.to_lowercase();
        let accepted = cand.from_override
            && ask.raise_authorized
            && ask.override_.as_ref().is_some_and(|o| o.accept_dependence);
        if !accepted && ctx.hard.iter().any(|(_, f)| *f == family) {
            let names: Vec<String> = ctx
                .hard
                .iter()
                .map(|(seat, f)| format!("{seat}({f})"))
                .collect();
            return Err(rejection(
                "independence-unsatisfiable",
                format!(
                    "{}: executor \"{id}\" (family \"{}\") is not independent of {}",
                    label(policy),
                    facts.family,
                    names.join(", ")
                ),
            ));
        }
    }

    // The invocation: a pin must exist and carry the posture; otherwise the transport's choice.
    let invocation_facts = match (&cand.pin, &cand.invocation) {
        (Some(pinned), _) => match facts.invocations.iter().find(|i| &i.id == pinned && i.carries_posture) {
            Some(found) => Some(found),
            None => {
                return Err(rejection(
                    "pin-unsatisfiable",
                    format!("{}: invocation \"{pinned}\" of \"{id}\" is not available for this seat, and a pinned invocation is never swapped", label(policy)),
                ))
            }
        },
        (None, Some(chosen)) => facts.invocations.iter().find(|i| &i.id == chosen),
        // A native agent (or an invocation with no id) carries the posture without naming one.
        (None, None) if facts.unnamed_carries => None,
        (None, None) => {
            return Err(rejection("posture-unavailable", format!("executor \"{id}\" has no invocation that can carry this seat's posture")));
        }
    };

    if ask.posture.blind && !cand.leases {
        return Err(rejection("blind-in-process", format!("executor \"{id}\" would run in-process, where no sandbox can keep a blind role blind")));
    }

    // Effort: the cell's promise, raised (never lowered) by an override, rendered by the CLI.
    let cell_effort = cand.entry.as_ref().and_then(|e| e.effort);
    let override_effort = ask.override_.as_ref().and_then(|o| o.effort);
    if let (Some(over), Some(cell)) = (override_effort, cell_effort) {
        if over < cell {
            return Err(rejection(
                "effort-below-cell",
                format!("{}: override effort {} is below the cell's {}; an override may only keep or raise it", label(policy), over.name(), cell.name()),
            ));
        }
    }
    let (effort, effort_source) = match (override_effort, cell_effort) {
        (Some(over), _) => (Some(over), "override"),
        (None, Some(cell)) => (Some(cell), "cell"),
        (None, None) => (None, "invocation-default"),
    };
    if let Some(want) = effort {
        let rendered: Vec<Effort> = invocation_facts
            .map(|i| i.efforts.clone())
            .unwrap_or_default();
        if !rendered.contains(&want) {
            let mut refusal = rejection(
                "effort-unsupported",
                format!(
                    "{}: invocation \"{}\" cannot render effort {}; it renders [{}]",
                    label(policy),
                    invocation_facts.map(|i| i.id.as_str()).unwrap_or("none"),
                    want.name(),
                    rendered
                        .iter()
                        .map(|e| e.name())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            );
            refusal.rendered = rendered;
            return Err(refusal);
        }
    }

    let account_ids = match &pool {
        Some(p) => order_accounts(
            ctx,
            p,
            policy.pool.is_none().then_some(facts.family.as_str()),
            invocation_facts.and_then(|i| i.cli.as_deref()),
            id,
            cand.entry.as_ref().map(|e| e.model.as_str()),
        )?,
        None => Vec::new(),
    };

    Ok(Candidate {
        executor: id.clone(),
        family: facts.family.clone(),
        invocation: invocation_facts
            .map(|i| i.id.clone())
            .or_else(|| cand.invocation.clone()),
        model: cand.model(),
        model_source: match (&cand.entry, cand.leases) {
            (Some(_), true) => format!("modelPolicies.{}.{}", facts.family, policy.tier.name()),
            _ => "no-model-needed".to_string(),
        },
        effort,
        effort_source: effort_source.to_string(),
        pool,
        account: account_ids.first().cloned(),
        accounts: account_ids,
        mechanism: cand.mechanism,
        source: cand.source.clone(),
        pinned: cand.pin.is_some(),
    })
}

/// Why an account cannot take a launch through `cli` right now, in the order the rule checks it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unready {
    Disabled,
    NoLoginStore,
    Quarantined,
    ProbeFailed,
}

impl Unready {
    /// Whether the account is enabled and holds the login store (it may still be quarantined or failed).
    pub fn holds_login(self) -> bool {
        matches!(self, Unready::Quarantined | Unready::ProbeFailed)
    }
}

/// The one readiness rule of an account: disabled, no login store for `cli`, quarantined at `now`, failed probe.
/// `None` means ready. The walk's own failed accounts are judged by the caller.
pub fn account_unready(account: &AccountFacts, cli: Option<&str>, now: u64) -> Option<Unready> {
    if account.disabled {
        Some(Unready::Disabled)
    } else if cli.is_some_and(|c| !account.clis.iter().any(|x| x == c)) {
        Some(Unready::NoLoginStore)
    } else if account.quarantined_until.is_some_and(|until| until > now) {
        Some(Unready::Quarantined)
    } else if account.probe == Probe::Failed {
        Some(Unready::ProbeFailed)
    } else {
        None
    }
}

/// Accounts of `pool` in lease order for a launch through `cli`. A pool with no account runs on the
/// executor's own login, which only the implicit pool named after the family may do: `own_login_family`
/// is that family, and `None` when a persona named the pool, which must then be paid by its own accounts.
fn order_accounts(
    ctx: &Ctx,
    pool: &str,
    own_login_family: Option<&str>,
    cli: Option<&str>,
    executor: &str,
    model: Option<&str>,
) -> Result<Vec<String>, Refusal> {
    let all = ctx
        .accounts
        .pools
        .get(pool)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    if all.is_empty() {
        return if own_login_family == Some(pool) {
            Ok(Vec::new())
        } else {
            Err(rejection("pool-unusable", format!("executor \"{executor}\" with model \"{}\" is not served: pool \"{pool}\" has no account, so nothing can pay for the call", model.unwrap_or(""))))
        };
    }
    let usable: Vec<&AccountFacts> = all
        .iter()
        .filter(|a| account_unready(a, cli, ctx.now).is_none_or(Unready::holds_login))
        .collect();
    if usable.is_empty() {
        return Err(rejection(
            "pool-unusable",
            format!("executor \"{executor}\" is not served: no enabled account of pool \"{pool}\" holds a \"{}\" login store", cli.unwrap_or("")),
        ));
    }
    let mut ready: Vec<&AccountFacts> = usable
        .iter()
        .copied()
        .filter(|a| {
            account_unready(a, cli, ctx.now).is_none()
                && !ctx
                    .walk
                    .failed_accounts
                    .iter()
                    .any(|f| f.pool == pool && f.account == a.id)
        })
        .collect();
    if ready.is_empty() {
        return Err(rejection(
            "no-account-available",
            format!("every usable account of pool \"{pool}\" is quarantined, failed its probe or failed earlier in this walk"),
        ));
    }
    let rank = |a: &AccountFacts| (!a.sticky, a.probe != Probe::Ok);
    ready.sort_by_key(|a| rank(a));
    Ok(ready.into_iter().map(|a| a.id.clone()).collect())
}
