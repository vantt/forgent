mod common;

use common::{key, plain, register_new, request, spec_limits, t, SeqIds};
use fgos_mailbox_core::{MailboxState, Refusal, ResolveRefusal};

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|n| n.to_string()).collect()
}

fn candidate_names(refusal: &ResolveRefusal) -> Vec<String> {
    match refusal {
        ResolveRefusal::Ambiguous { candidates } | ResolveRefusal::Unknown { candidates } => {
            candidates.iter().map(|n| n.as_str().to_string()).collect()
        }
        ResolveRefusal::Group => Vec::new(),
    }
}

/// An id source that always draws `0x9c5`, so a colliding head that wanted
/// the suffix `9c` is named `…-9c5`, a name the first head's exact name
/// prefixes.
struct Draws9c5;

impl fgos_mailbox_core::IdSource for Draws9c5 {
    fn next_u64(&mut self) -> u64 {
        0x9c5
    }
}

/// An exact short name names that head and no other: it wins over a longer
/// name it prefixes, and when the store judged that head dead the name is
/// refused, never passed on to the live head it prefixes (owner decision Q2
/// option B applies to prefixes and candidates only). The same holds for
/// an exact writer key.
#[test]
fn exact_short_name_wins_over_a_longer_name_it_prefixes() {
    let limits = spec_limits();
    let mut ids = SeqIds::default();
    let mut state = MailboxState::new();
    let exact = register_new(
        &mut state,
        request("k1", "codex", Some("9c"), "h1"),
        t(1),
        &limits,
        &mut ids,
    );
    // A second head that wants the same two characters gets three, here
    // drawn so that the first head's name prefixes it.
    let longer = match state
        .register(
            request("k2", "codex", Some("9c"), "h2"),
            None,
            t(1),
            &limits,
            &mut Draws9c5,
        )
        .unwrap()
    {
        fgos_mailbox_core::Registered::Created { name, .. } => name.as_str().to_string(),
        other => panic!("{other:?}"),
    };
    assert_eq!(exact, "forgent-codex-9c");
    assert_eq!(longer, "forgent-codex-9c5");
    // A live head whose key the first head's key prefixes.
    register_new(
        &mut state,
        request("k10", "claude", Some("2b"), "h3"),
        t(1),
        &limits,
        &mut ids,
    );

    let found = state.resolve("forgent-codex-9c").unwrap();
    assert_eq!(found.key.as_str(), "k1");

    let send = |state: &mut MailboxState, to: &str, ids: &mut SeqIds| {
        let mut req = plain("sender", to, "for the dead head only");
        req.dead_keys = [key("k1")].into_iter().collect();
        state.send(req, t(2), &limits, ids)
    };
    let to_dead_name = send(&mut state, &exact, &mut ids);
    assert!(
        matches!(to_dead_name, Err(Refusal::UnknownName { .. })),
        "the exact name of a dead head went to {to_dead_name:?}"
    );
    let to_dead_key = send(&mut state, "k1", &mut ids);
    assert!(
        matches!(to_dead_key, Err(Refusal::UnknownName { .. })),
        "the exact key of a dead head went to {to_dead_key:?}"
    );
    assert_eq!(state.messages().count(), 0);
}

#[test]
fn a_unique_prefix_resolves() {
    let limits = spec_limits();
    let mut ids = SeqIds::default();
    let mut state = MailboxState::new();
    register_new(
        &mut state,
        request("k1", "codex", None, "h1"),
        t(1),
        &limits,
        &mut ids,
    );
    register_new(
        &mut state,
        request("k2", "claude", Some("2b"), "h2"),
        t(1),
        &limits,
        &mut ids,
    );

    assert_eq!(state.resolve("forgent-codex").unwrap().key.as_str(), "k1");
}

#[test]
fn an_ambiguous_prefix_is_refused_and_lists_both_candidates() {
    let limits = spec_limits();
    let mut ids = SeqIds::default();
    let mut state = MailboxState::new();
    let a = register_new(
        &mut state,
        request("k1", "codex", None, "h1"),
        t(1),
        &limits,
        &mut ids,
    );
    let b = register_new(
        &mut state,
        request("k2", "codex", None, "h2"),
        t(1),
        &limits,
        &mut ids,
    );
    register_new(
        &mut state,
        request("k3", "claude", Some("2b"), "h3"),
        t(1),
        &limits,
        &mut ids,
    );

    let refusal = state.resolve("forgent-codex").unwrap_err();
    assert!(
        matches!(refusal, ResolveRefusal::Ambiguous { .. }),
        "{refusal:?}"
    );
    let mut expected = vec![a, b];
    expected.sort();
    assert_eq!(candidate_names(&refusal), expected);
}

#[test]
fn a_unique_key_prefix_resolves_when_no_short_name_matches_and_an_exact_key_wins_over_a_longer_key_or_a_short_name_it_prefixes(
) {
    let limits = spec_limits();
    let mut ids = SeqIds::default();
    let mut state = MailboxState::new();
    register_new(
        &mut state,
        request("0f3a-uuid", "codex", None, "h1"),
        t(1),
        &limits,
        &mut ids,
    );
    register_new(
        &mut state,
        request("77aa-uuid", "codex", None, "h2"),
        t(1),
        &limits,
        &mut ids,
    );

    assert_eq!(state.resolve("0f3").unwrap().key.as_str(), "0f3a-uuid");
    // agy heads keyed by terminal-root pid: 1234 prefixes 12345.
    register_new(
        &mut state,
        request("1234", "agy", None, "h3"),
        t(1),
        &limits,
        &mut ids,
    );
    register_new(
        &mut state,
        request("12345", "agy", None, "h4"),
        t(1),
        &limits,
        &mut ids,
    );
    assert_eq!(state.resolve("1234").unwrap().key.as_str(), "1234");
    assert!(matches!(
        state.resolve("123"),
        Err(ResolveRefusal::Ambiguous { .. })
    ));
    // An exact key beats a short name it prefixes: exact answers always come before prefixes.
    let named = register_new(
        &mut state,
        request("k-named", "codex", None, "h5"),
        t(1),
        &limits,
        &mut ids,
    );
    let key_like_name = &named[..named.len() - 1];
    register_new(
        &mut state,
        request(key_like_name, "codex", None, "h6"),
        t(1),
        &limits,
        &mut ids,
    );
    assert_eq!(
        state.resolve(key_like_name).unwrap().key.as_str(),
        key_like_name
    );
}

#[test]
fn an_unknown_name_is_refused_and_lists_the_current_names() {
    let limits = spec_limits();
    let mut ids = SeqIds::default();
    let mut state = MailboxState::new();
    register_new(
        &mut state,
        request("k1", "claude", Some("2b"), "h1"),
        t(1),
        &limits,
        &mut ids,
    );
    register_new(
        &mut state,
        request("k2", "agy", Some("4e"), "h2"),
        t(1),
        &limits,
        &mut ids,
    );

    let refusal = state.resolve("mdview-claude-1a").unwrap_err();
    assert!(
        matches!(refusal, ResolveRefusal::Unknown { .. }),
        "{refusal:?}"
    );
    assert_eq!(
        candidate_names(&refusal),
        names(&["forgent-agy-4e", "forgent-claude-2b"])
    );
}

#[test]
fn a_comma_space_or_star_in_the_query_is_refused_as_a_group() {
    let limits = spec_limits();
    let mut ids = SeqIds::default();
    let mut state = MailboxState::new();
    register_new(
        &mut state,
        request("k1", "claude", Some("2b"), "h1"),
        t(1),
        &limits,
        &mut ids,
    );

    for query in [
        "forgent-claude-2b,forgent-agy-4e",
        "forgent claude",
        "forgent-*",
        "a\tb",
    ] {
        assert_eq!(
            state.resolve(query).unwrap_err(),
            ResolveRefusal::Group,
            "{query}"
        );
    }
}

/// Owner decision Q2 option B (2026-10-22): name resolution at `send`
/// skips every binding the store judged `Dead`. A name whose only binding
/// is dead is unknown; a prefix it shared with a live head resolves to the
/// live one.
#[test]
fn a_name_whose_only_binding_is_judged_dead_is_unknown_and_a_shared_prefix_resolves_to_the_live_head(
) {
    let limits = spec_limits();
    let mut ids = SeqIds::default();
    let mut state = MailboxState::new();
    let dead_name = register_new(
        &mut state,
        request("k-dead", "codex", None, "h1"),
        t(1),
        &limits,
        &mut ids,
    );
    register_new(
        &mut state,
        request("k-live", "codex", None, "h2"),
        t(1),
        &limits,
        &mut ids,
    );
    register_new(
        &mut state,
        request("sender", "claude", Some("2b"), "h3"),
        t(1),
        &limits,
        &mut ids,
    );
    let send = |state: &mut MailboxState, to: &str, dead: &[&str], ids: &mut SeqIds| {
        let mut req = plain("sender", to, "hello");
        req.dead_keys = dead.iter().map(|k| key(k)).collect();
        state.send(req, t(2), &limits, ids)
    };

    let to_dead = send(&mut state, &dead_name, &["k-dead"], &mut ids);
    assert!(
        matches!(&to_dead, Err(Refusal::UnknownName { candidates }) if !candidates.iter().any(|n| n.as_str() == dead_name)),
        "{to_dead:?}"
    );
    let by_prefix = send(&mut state, "forgent-codex", &["k-dead"], &mut ids).unwrap();
    assert_eq!(state.message(&by_prefix.id).unwrap().to.as_str(), "k-live");
    // Judged alive, the same prefix is ambiguous as before.
    let ambiguous = send(&mut state, "forgent-codex", &[], &mut ids);
    assert!(
        matches!(ambiguous, Err(Refusal::AmbiguousName { .. })),
        "{ambiguous:?}"
    );
}

/// A reply to the name of an ended head that held a role is delivered to the
/// role and read by the role's next holder; a dead head that never held a
/// role is still refused as unknown.
#[test]
fn a_reply_to_an_ended_role_holder_reaches_the_next_holder_of_the_role() {
    use fgos_mailbox_core::{Checkpoint, Generation};
    let limits = spec_limits();
    let mut ids = SeqIds::default();
    let mut state = MailboxState::new();
    let role = "head:supervisor-forgent";
    register_new(
        &mut state,
        request("a", "codex", Some("aa"), "ha"),
        t(1),
        &limits,
        &mut ids,
    );
    let first_name = register_new(
        &mut state,
        request("s1", "claude", Some("s1"), "hs1"),
        t(1),
        &limits,
        &mut ids,
    );
    register_new(
        &mut state,
        request("plain", "claude", Some("pl"), "hp"),
        t(1),
        &limits,
        &mut ids,
    );

    // No mail was ever addressed to the role. The session holds the role in
    // Identity, which the caller stamps on the mail the session sends.
    let g1 = Generation::FIRST;
    let mut ask = plain("s1", "a", "question");
    ask.from_role = Some(role.into());
    state.send(ask, t(2), &limits, &mut ids).unwrap();
    let mut plain_ask = plain("plain", "a", "question");
    plain_ask.from_role = None;
    state.send(plain_ask, t(2), &limits, &mut ids).unwrap();

    // It ends; the store judges it dead. The reply names the ended session.
    let dead: std::collections::BTreeSet<_> = [key("s1"), key("plain")].into_iter().collect();
    let mut reply = plain("a", &first_name, "the answer");
    reply.dead_keys = dead.clone();
    let sent = state.send(reply, t(4), &limits, &mut ids).unwrap();
    assert_eq!(
        state.message(&sent.id).unwrap().to_role.as_deref(),
        Some(role)
    );
    assert_eq!(sent.to_inherited_role.as_deref(), Some(role));
    assert!(!sent.to_nudge);

    // A later session of the role reads it.
    register_new(
        &mut state,
        request("s2", "claude", Some("s2"), "hs2"),
        t(5),
        &limits,
        &mut ids,
    );
    let later = state.claim_with_roles(
        &key("s2"),
        g1,
        Checkpoint::Step,
        t(6),
        &limits,
        &mut ids,
        &|binding, r| r == role && binding.key == key("s2"),
    );
    assert_eq!(
        later.items.iter().map(|i| i.id.clone()).collect::<Vec<_>>(),
        vec![sent.id]
    );

    // A name that was never a role holder stays unknown.
    let plain_name = state
        .binding(&key("plain"))
        .unwrap()
        .name
        .as_str()
        .to_string();
    let mut stray = plain("a", &plain_name, "nobody");
    stray.dead_keys = dead;
    assert!(matches!(
        state.send(stray, t(7), &limits, &mut ids),
        Err(Refusal::UnknownName { .. })
    ));
}

fn role_scene() -> (MailboxState, SeqIds, fgos_mailbox_core::Limits) {
    let limits = spec_limits();
    let mut ids = SeqIds::default();
    let mut state = MailboxState::new();
    for (k, suffix, head) in [("a", "aa", "ha"), ("s1", "s1", "hs1")] {
        register_new(
            &mut state,
            request(k, "claude", Some(suffix), head),
            t(1),
            &limits,
            &mut ids,
        );
    }
    (state, ids, limits)
}

/// A send to a role alias; `otherwise` is an ambiguous refusal so a test can
/// tell it from any refusal the core makes itself.
fn to_role_alias(from: &str, role: &str, dead: &[&str]) -> fgos_mailbox_core::SendRequest<'static> {
    let mut req = plain(from, "unused", "answer");
    req.to = fgos_mailbox_core::Recipient::RoleHeld {
        role: role.to_string(),
        otherwise: fgos_mailbox_core::AliasRefusal::Ambiguous {
            candidates: Vec::new(),
        },
    };
    req.dead_keys = dead.iter().map(|d| key(d)).collect();
    req
}

fn is_otherwise<T: std::fmt::Debug>(result: &Result<T, Refusal>) -> bool {
    matches!(
        result,
        Err(Refusal::Alias(
            fgos_mailbox_core::AliasRefusal::Ambiguous { .. }
        ))
    )
}

/// A role alias no live head holds is kept on the ended anchor that last
/// sent mail as the role, and a third session that takes the role reads it.
#[test]
fn a_role_alias_held_on_an_ended_anchor_is_claimed_by_the_roles_next_holder() {
    use fgos_mailbox_core::{Checkpoint, Generation};
    let (mut state, mut ids, limits) = role_scene();
    let role = "head:supervisor-forgent";
    let mut ask = plain("s1", "a", "question");
    ask.from_role = Some(role.into());
    state.send(ask, t(2), &limits, &mut ids).unwrap();

    let sent = state
        .send(to_role_alias("a", role, &["s1"]), t(3), &limits, &mut ids)
        .unwrap();
    assert_eq!(
        state.message(&sent.id).unwrap().to_role.as_deref(),
        Some(role)
    );
    register_new(
        &mut state,
        request("s3", "claude", Some("s3"), "hs3"),
        t(4),
        &limits,
        &mut ids,
    );
    let claimed = state.claim_with_roles(
        &key("s3"),
        Generation::FIRST,
        Checkpoint::Step,
        t(5),
        &limits,
        &mut ids,
        &|binding, r| r == role && binding.key == key("s3"),
    );
    assert_eq!(
        claimed
            .items
            .iter()
            .map(|i| i.id.clone())
            .collect::<Vec<_>>(),
        vec![sent.id]
    );
}

/// An ended holder that never sent mail as the role left no stamp, so the
/// alias keeps the refusal it had.
#[test]
fn a_role_alias_whose_only_ended_holder_never_sent_mail_is_refused_with_its_otherwise_reason() {
    let (mut state, mut ids, limits) = role_scene();
    let result = state.send(
        to_role_alias("a", "head:supervisor-forgent", &["s1"]),
        t(3),
        &limits,
        &mut ids,
    );
    assert!(is_otherwise(&result), "{result:?}");
}

/// A role whose stamped sender is still alive is not held: the alias keeps
/// the refusal it had.
#[test]
fn a_role_alias_whose_anchor_is_still_alive_is_refused_with_its_otherwise_reason() {
    let (mut state, mut ids, limits) = role_scene();
    let role = "head:supervisor-forgent";
    let mut ask = plain("s1", "a", "question");
    ask.from_role = Some(role.into());
    state.send(ask, t(2), &limits, &mut ids).unwrap();
    let result = state.send(to_role_alias("a", role, &[]), t(3), &limits, &mut ids);
    assert!(is_otherwise(&result), "{result:?}");
}

/// A role from Identity that is over-long or outside the `kind:name`
/// alphabet is dropped from the stamp, so it cannot inflate a header.
#[test]
fn a_from_role_that_is_too_long_or_outside_the_alphabet_is_not_stamped() {
    let (mut state, mut ids, limits) = role_scene();
    let long = format!(
        "head:{}",
        "x".repeat(limits.frame.max_header_chars as usize)
    );
    for (n, bad) in [long.as_str(), "Head:x", "head:a\"b"]
        .into_iter()
        .enumerate()
    {
        let mut ask = plain("s1", "a", "question");
        ask.from_role = Some(bad.to_string());
        let sent = state.send(ask, t(2 + n as u64), &limits, &mut ids).unwrap();
        assert_eq!(state.message(&sent.id).unwrap().reply_role, None, "{bad}");
    }
}
