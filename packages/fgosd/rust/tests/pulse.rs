//! What the real binary sends to projects: each its own release every 60 s, whatever the others do. The clock is
//! real, so these tests take minutes' worth of waiting side by side.

mod support;

use std::time::{Duration, Instant};

use support::{kill, wait_for, Account};

const WITHIN: Duration = Duration::from_secs(10);

#[test]
fn each_project_is_pulsed_on_its_own_release_every_sixty_seconds_beside_a_hung_one() {
    let mut account = Account::new("beats");
    account.project("rolled", 'b');
    let first_release = account.release('b');
    let hung = account.project("hung", 'a');
    std::fs::write(hung.join("hang"), "600").unwrap();
    account.start_guard();

    wait_for("the first pulse", WITHIN, || {
        (account.sent("rolled").len() == 1).then_some(())
    });
    // Rolled back between two pulses.
    let second_release = account.release('a');
    account.activate("rolled", 'a');

    let sent = wait_for("two beats", Duration::from_secs(135), || {
        Some(account.sent("rolled")).filter(|sent| sent.len() >= 3)
    });
    let releases: Vec<&str> = sent.iter().map(|s| s.release.as_str()).collect();
    assert_eq!(releases, [&first_release, &second_release, &second_release]);
    for pair in sent.windows(2) {
        let gap = pair[1].at_ms - pair[0].at_ms;
        assert!((55_000..=65_000).contains(&gap), "gap of {gap} ms");
    }
    assert_eq!(
        account.sent("hung").len(),
        1,
        "a running pulse is not doubled"
    );
    assert_eq!(
        account.note("hung").as_deref(),
        Some("last pulse still running")
    );
}

#[test]
fn six_hung_projects_delay_a_healthy_one_by_at_most_forty_five_seconds() {
    let mut account = Account::new("crowd");
    for n in 1..=6 {
        let hung = account.project(&format!("hung{n}"), 'a');
        std::fs::write(hung.join("hang"), "600").unwrap();
    }
    // Last in line: every hung project is asked before it.
    account.project("zz-healthy", 'a');
    let start = Instant::now();
    account.start_guard();
    wait_for(
        "the healthy project's pulse",
        Duration::from_secs(60),
        || (!account.sent("zz-healthy").is_empty()).then_some(()),
    );
    let waited = start.elapsed();
    assert!(waited <= Duration::from_secs(48), "waited {waited:?}");
}

#[test]
fn a_pulse_gets_the_entry_over_the_daemons_environment_and_what_cannot_run_is_said() {
    let mut account = Account::new("environment");
    let project = account.project("one", 'a');
    account.enter("gone");
    let bare = account.enter("bare");
    std::fs::create_dir_all(&bare).unwrap();
    // An activation record that never answers.
    #[cfg(unix)]
    {
        let record = account.enter("stuck").join(".fgos").join("installation");
        std::fs::create_dir_all(&record).unwrap();
        let made = std::process::Command::new("mkfifo")
            .arg(record.join("activation.json"))
            .status()
            .unwrap();
        assert!(made.success());
    }
    account.start_guard();

    let tools = wait_for("the pulse", WITHIN, || {
        std::fs::read_to_string(project.join("tools"))
            .ok()
            .filter(|t| !t.is_empty())
    });
    assert_eq!(tools, "node claude herdr");
    let environment = std::fs::read_to_string(project.join("environment")).unwrap();
    for line in ["FGOSD_TEST_ENTRY=one", "FGOSD_TEST_INHERITED=yes"] {
        assert!(
            environment.lines().any(|l| l == line),
            "{line}: {environment}"
        );
    }
    wait_for("the reasons", WITHIN, || {
        let said = |project: &str, note: &str| account.note(project).as_deref() == Some(note);
        (said("gone", "project directory is missing") && said("bare", "no ready release"))
            .then_some(())
    });
    #[cfg(unix)]
    {
        let running = account.status().unwrap().running;
        assert!(
            running.iter().any(|pulse| pulse.project == "stuck"),
            "{running:?}"
        );
    }
}

#[test]
fn a_worker_killed_in_the_middle_of_a_pulse_does_not_start_it_twice() {
    let mut account = Account::new("twice");
    let project = account.project("one", 'a');
    std::fs::write(project.join("hang"), "600").unwrap();
    account.start_guard();
    let first = account.worker(0);
    wait_for("the pulse to be recorded", WITHIN, || {
        (account.sent("one").len() == 1 && !account.status()?.running.is_empty()).then_some(())
    });

    kill(first);
    account.worker(first);
    // Past the next beat.
    wait_for("the next beat", Duration::from_secs(70), || {
        (account.note("one").as_deref() == Some("last pulse still running")).then_some(())
    });
    std::thread::sleep(Duration::from_secs(3));
    assert_eq!(account.sent("one").len(), 1);
}
