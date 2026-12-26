//! Typed-channel selection and send-path reporting, not terminal classification (typed_wake owns it).
#![cfg(target_os = "linux")]
use crate::common::{
    limits,
    record::{key, name_of, send_req, TempFgos, T0},
};
use fgos_mailbox::{
    adapters::{version::VersionSources, NudgeChannel, TestedClis},
    nudge::Nudge,
    record::{Reported, Wait},
    verbs::send,
};
use fgos_mailbox_core::{Cli, RegisterRequest};
use fgos_process::facts::Record;
use std::cell::RefCell;

struct Attempt {
    seen: RefCell<Vec<NudgeChannel>>,
    queue_refusal: Option<&'static str>,
    typed_refusal: Option<&'static str>,
}
impl Nudge for Attempt {
    fn nudge(
        &self,
        channel: NudgeChannel,
        _: &fgos_mailbox_core::WriterKey,
        _: &Record,
    ) -> Result<(), String> {
        self.seen.borrow_mut().push(channel);
        let refusal = match channel {
            NudgeChannel::Typed => self.typed_refusal,
            _ => self.queue_refusal,
        };
        refusal.map_or(Ok(()), |why| Err(why.into()))
    }
}

#[test]
fn the_typed_channel_needs_no_version_while_push_needs_a_measured_one_and_hooks_stay_deferred() {
    let tested = TestedClis::embedded();
    for cli in ["claude", "codex", "agy", "pi", "omp"] {
        for version in [Some("9.9.9"), None] {
            assert_eq!(
                tested.nudge_channels_for(cli, version),
                vec![NudgeChannel::Typed],
                "{cli} {version:?}"
            );
        }
    }
    // codex 0.166.0 is also measured for the queue push, which goes first.
    assert_eq!(
        tested.nudge_channels_for("codex", Some("0.166.0")),
        vec![NudgeChannel::CodexQueue, NudgeChannel::Typed]
    );
    assert!(!tested.contains(fgos_mailbox::hook::Adapter::Agy));
    assert!(!tested.stop_drains().contains(&Cli::new("agy").unwrap()));
}

#[test]
fn sends_name_the_actual_local_path_and_a_typed_wake_is_not_repeated_while_unread() {
    for (version, untested, queue_refusal, typed_refusal, expected_seen, expected_path) in [
        (
            "0.162.1",
            true,
            None,
            None,
            vec![NudgeChannel::CodexQueue],
            "local-pushed",
        ),
        (
            "0.166.0",
            true,
            Some("queue-down"),
            None,
            vec![NudgeChannel::CodexQueue, NudgeChannel::Typed],
            "local-typed",
        ),
        (
            "0.166.0",
            true,
            Some("queue-down"),
            Some("composer-not-empty"),
            vec![NudgeChannel::CodexQueue, NudgeChannel::Typed],
            "local-next-tool-call",
        ),
        // The line reached the pane and was not confirmed: not reported as never sent.
        (
            "0.163.0",
            true,
            None,
            Some("delivery-unknown"),
            vec![NudgeChannel::Typed],
            "local-typed-unconfirmed",
        ),
        // A version the queue was not measured on: only the typed channel is tried.
        (
            "0.163.0",
            true,
            None,
            None,
            vec![NudgeChannel::Typed],
            "local-typed",
        ),
    ] {
        let fgos = TempFgos::new("typed-send");
        let record = fgos.record();
        let held = record
            .hold(Wait::Try, T0, &limits(), |state, ids| {
                Reported::changing(
                    state
                        .register(
                            RegisterRequest {
                                key: key("recipient"),
                                cli: Cli::new("codex").unwrap(),
                                project: "example".into(),
                                own_suffix: None,
                                head: String::new(),
                            },
                            None,
                            T0,
                            &limits(),
                            ids,
                        )
                        .unwrap(),
                )
            })
            .unwrap();
        let name = name_of(&held.value.value);
        let program = fgos.scratch().join("codex");
        fgos_process::test_support::install_script(
            &program,
            format!("#!/bin/sh\necho 'codex-cli {version}'\n").as_bytes(),
        );
        let versions = VersionSources {
            claude_sessions: None,
            codex_program: program,
            max_read_bytes: 65536,
        };
        let attempt = Attempt {
            seen: RefCell::new(vec![]),
            queue_refusal,
            typed_refusal,
        };
        let request = |body| {
            let mut req = send_req("sender", &name, body);
            req.wake = true;
            req.nudge_clis = TestedClis::embedded().nudge_clis();
            req
        };
        let sent = send(
            &record,
            request("mail body never enters the nudge port"),
            Wait::Try,
            T0,
            &limits(),
            &versions,
            &attempt,
        );
        assert!(sent.recorded);
        assert_eq!(sent.path, Some(expected_path));
        assert_eq!(attempt.seen.borrow().as_slice(), expected_seen.as_slice());
        if expected_path == "local-typed-unconfirmed" {
            assert!(sent.text.contains("The nudge may not have reached it"));
            assert!(!sent.text.contains("could not be nudged"));
            assert!(!sent.text.contains("no new wake was sent"));
        } else if let Some(cause) = typed_refusal {
            assert!(sent
                .text
                .contains(&format!("could not be nudged ({cause})")));
        }
        // A version no recording covers is reported as untested, whatever channel it has.
        assert_eq!(
            sent.text.contains(&format!(
                "Its CLI version {version} is not one this mailbox was tested against; the hook still delivers, but nothing beyond that is verified."
            )),
            untested,
            "untested-version notice for {version}"
        );
        if expected_path.starts_with("local-typed") {
            let second = send(
                &record,
                request("second mail"),
                Wait::Try,
                T0,
                &limits(),
                &versions,
                &attempt,
            );
            assert!(second
                .text
                .contains("An earlier nudge to it is still unread"));
            assert_eq!(attempt.seen.borrow().len(), expected_seen.len());
        }
    }
}
