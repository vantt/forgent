//! The herdr driver against a fake `herdr` binary (`FGOS_HERDR_BIN` style):
//! argv per capability, absent and hung herdr, incarnation over a real socket.

use fgos_terminal_control::core::{Core, CoreConfig};
use fgos_terminal_control::driver::herdr::{HerdrConfig, HerdrDriver};
use fgos_terminal_control::driver::*;
use fgos_terminal_control::policy::{measured_split::MeasuredSplit, Limits};
use fgos_terminal_control::port::{
    AnchorPane, CapabilitiesAsk, Refusal, ServerIncarnation, MAX_RECENT_LINES,
};
#[cfg(unix)]
use std::path::Path;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

fn fake_bin() -> String {
    format!(
        "{}/tests/fixtures/herdr/fake-herdr.sh",
        env!("CARGO_MANIFEST_DIR")
    )
}

fn scratch(name: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let dir = fgos_process::test_support::temp_dir().join(format!(
        "tcd-{}-{}-{name}",
        std::process::id(),
        N.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

struct Fake {
    dir: PathBuf,
    config: HerdrConfig,
}

impl Fake {
    fn new(name: &str) -> Self {
        let dir = scratch(name);
        let mut config = HerdrConfig::new(fake_bin());
        config.timeout_ms = 5_000;
        config.env.push((
            "FAKE_HERDR_LOG".into(),
            dir.join("log").to_string_lossy().into_owned(),
        ));
        Fake { dir, config }
    }

    fn env(mut self, key: &str, value: &str) -> Self {
        self.config.env.push((key.into(), value.into()));
        self
    }

    fn driver(&self) -> HerdrDriver {
        HerdrDriver::new(self.config.clone())
    }

    /// Argv of every logged call, arguments joined by a space.
    fn calls(&self) -> Vec<String> {
        std::fs::read_to_string(self.dir.join("log"))
            .unwrap_or_default()
            .lines()
            .map(|l| l.trim_end_matches('\t').replace('\t', " "))
            .collect()
    }
}

impl Drop for Fake {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn core_config(fake: &Fake) -> CoreConfig {
    CoreConfig {
        state_root: fake.dir.join("state"),
        limits: Limits {
            min_cols: 1,
            min_rows: 1,
            max_panes_per_tab: 4,
        },
        allocation_grace_ms: 60_000,
        launch_identify_timeout_ms: 200,
        shell_ready_timeout_ms: 200,
    }
}

fn is_unsupported<T: std::fmt::Debug>(r: DriverResult<T>) -> bool {
    matches!(r, Err(Refusal::Unsupported { .. }))
}

fn is_unknown<T: std::fmt::Debug>(r: DriverResult<T>) -> bool {
    matches!(r, Err(Refusal::Unknown { .. }))
}

#[cfg(unix)]
#[test]
fn declares_what_herdr_can_do_after_one_probe() {
    let fake = Fake::new("caps");
    let driver = fake.driver();
    let caps = driver.capabilities();
    for expected in [
        "tab.create",
        "pane.split",
        "pane.close",
        "pane.run",
        "send.text",
        "send.keys",
        "read.screen",
        "process.info",
        "activity.state",
        "label",
        "focus",
        "layout.geometry",
    ] {
        assert!(caps.contains(&expected), "{expected} missing from {caps:?}");
    }
    assert_eq!(caps.contains(&"server.incarnation"), cfg!(unix));
    assert!(caps.iter().all(|c| CAPABILITIES.contains(c)));
    // The probe ran two commands; declaring again asks nothing more.
    let probed = fake.calls().len();
    let _ = driver.capabilities();
    assert_eq!(fake.calls().len(), probed);
    assert_eq!(
        fake.calls(),
        vec!["--version".to_string(), "pane layout --help".to_string()]
    );
}

#[cfg(unix)]
#[test]
fn each_capability_runs_the_expected_command() {
    let fake = Fake::new("argv");
    let d = fake.driver();

    let tab = d
        .tab_create(
            "lead-1",
            Some("/work"),
            &[("HOME".to_string(), "/h".to_string())],
        )
        .unwrap();
    assert_eq!(
        (tab.tab_id.as_str(), tab.pane_id.as_str()),
        ("wS:tF9", "wS:p59X")
    );
    let pane = d
        .pane_split(
            "wS:p59X",
            Direction::Down,
            0.3,
            Some("/w2"),
            &[("A".to_string(), "b".to_string())],
        )
        .unwrap();
    assert_eq!(pane.pane_id, "wS:p59Y");
    d.pane_run("wS:p59Y", "sh /tmp/launch.sh").unwrap();
    d.send_text("wS:p59Y", "hello world", true).unwrap();
    d.send_text("wS:p59Y", "draft", false).unwrap();
    let seen = d.activity_detail("wS:p59Y").unwrap();
    assert_eq!(
        (
            seen.state.as_deref(),
            seen.visible_idle,
            seen.visible_working
        ),
        (Some("idle"), true, false)
    );
    assert_eq!(
        (seen.matched_rule.as_deref(), seen.prompt_text.as_str()),
        (Some("live_prompt_box"), "❯ half typed\n")
    );
    d.send_keys("wS:p59Y", &["Escape".into(), "Enter".into()])
        .unwrap();
    assert_eq!(
        d.read_screen("wS:p59Y", Some(40), Some("visible")).unwrap(),
        "line one\nline two\n"
    );
    assert_eq!(d.process_info("wS:p59Y").unwrap().shell_pid, 2785881);
    assert_eq!(d.activity("wS:p59Y").unwrap().state, "working");
    d.label_pane("wS:p59Y", "seat 1").unwrap();
    d.focus("wS:p59Y").unwrap();
    assert_eq!(d.pane_liveness("wS:p59Y").unwrap(), PaneLiveness::Live);
    assert_eq!(d.layout_geometry("wS:p59Y").unwrap().panes.len(), 2);

    let calls: Vec<String> = fake.calls().into_iter().skip(2).collect();
    let expect = [
        "tab create --label lead-1 --no-focus --cwd /work --env HOME=/h",
        "pane split --pane wS:p59X --direction down --ratio 0.3 --no-focus --cwd /w2 --env A=b",
        "pane run wS:p59Y sh /tmp/launch.sh",
        "agent prompt wS:p59Y hello world",
        "pane send-text wS:p59Y draft",
        "agent explain wS:p59Y --json",
        "pane send-keys wS:p59Y Escape Enter",
        "pane read wS:p59Y --lines 40 --source visible",
        "pane process-info --pane wS:p59Y",
        "agent get wS:p59Y",
        "pane rename wS:p59Y seat 1",
        "pane get wS:p59Y",
        "tab focus wS:tD2",
        "pane get wS:p59Y",
        "pane layout --pane wS:p59Y",
    ];
    assert_eq!(&calls[..expect.len()], &expect);
}

#[cfg(unix)]
#[test]
fn split_ratio_is_the_share_the_existing_pane_keeps() {
    let fake = Fake::new("ratio");
    fake.driver()
        .pane_split("wS:p59X", Direction::Right, 0.5, None, &[])
        .unwrap();
    assert!(fake
        .calls()
        .iter()
        .any(|c| c.contains("--direction right --ratio 0.5")));
}

#[cfg(unix)]
#[test]
fn a_session_names_its_own_socket_and_reaches_herdr_through_its_environment() {
    let dir = scratch("env");
    let home = dir.join("home");
    let mut config = HerdrConfig::new(fake_bin());
    config.session = Some("confined-1".into());
    config.env.push((
        "FAKE_HERDR_LOG".into(),
        dir.join("log").to_string_lossy().into_owned(),
    ));
    config
        .env
        .push(("HOME".into(), home.to_string_lossy().into_owned()));
    config.timeout_ms = 5_000;
    let driver = HerdrDriver::new(config);
    let socket = home
        .join(".config/herdr/sessions/confined-1/herdr.sock")
        .to_string_lossy()
        .into_owned();
    assert_eq!(driver.socket_path().as_deref(), Some(socket.as_str()));
    match driver.server_incarnation() {
        Err(Refusal::Unknown { reason }) => assert!(
            reason.contains(&socket),
            "the incarnation looks at the session's own socket: {reason}"
        ),
        other => panic!("nothing listens there, got {other:?}"),
    }
    let log = std::fs::read_to_string(dir.join("log")).unwrap();
    assert!(
        !log.contains("status"),
        "a named session needs no `status server` to find its socket: {log}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_socket_follows_herdrs_layout_for_the_default_session_a_named_one_and_the_callers_own() {
    let with = |session: Option<&str>, socket: Option<&str>| {
        let mut config = HerdrConfig::new(fake_bin());
        config.session = session.map(String::from);
        config.socket_path = socket.map(String::from);
        config.env.push(("HOME".into(), "/home/op".into()));
        // Herdr's layout is written with `/`; a platform that joins with `\` is read the same way.
        HerdrDriver::new(config)
            .socket_path()
            .map(|path| path.replace('\\', "/"))
    };
    assert_eq!(
        with(None, None).as_deref(),
        Some("/home/op/.config/herdr/herdr.sock"),
        "no session is the default one"
    );
    assert_eq!(
        with(Some("default"), None).as_deref(),
        Some("/home/op/.config/herdr/herdr.sock")
    );
    assert_eq!(
        with(Some("fgos-worker"), None).as_deref(),
        Some("/home/op/.config/herdr/sessions/fgos-worker/herdr.sock")
    );
    assert_eq!(
        with(Some("fgos-worker"), Some("/own/herdr.sock")).as_deref(),
        Some("/own/herdr.sock"),
        "the caller's own socket wins"
    );
    assert_eq!(
        with(None, Some("/pane/herdr.sock")).as_deref(),
        Some("/pane/herdr.sock")
    );
    for bad in [
        "",
        "Upper",
        "1st",
        "a/b",
        "..",
        "has space",
        &"x".repeat(33),
    ] {
        assert_eq!(
            with(Some(bad), None),
            None,
            "{bad:?} is not a session name herdr accepts"
        );
    }
}

#[test]
fn absent_herdr_declares_nothing_and_every_op_is_unsupported() {
    let mut config = HerdrConfig::new("/nonexistent/herdr-bin");
    config.timeout_ms = 1_000;
    let d = HerdrDriver::new(config);
    assert!(d.capabilities().is_empty());
    assert!(is_unsupported(d.tab_create("x", None, &[])));
    assert!(is_unsupported(d.pane_split(
        "p",
        Direction::Down,
        0.5,
        None,
        &[]
    )));
    assert!(is_unsupported(d.read_screen("p", None, None)));
    assert!(is_unsupported(d.layout_geometry("p")));
    assert!(is_unsupported(d.server_incarnation()));
    assert!(is_unsupported(d.pane_liveness("p")));
}

#[cfg(unix)]
#[test]
fn a_hung_herdr_command_is_unknown_after_the_timeout() {
    for hung in ["agent get", "pane get"] {
        let mut fake = Fake::new("hang").env("FAKE_HERDR_HANG", hung);
        fake.config.timeout_ms = 400;
        let d = fake.driver();
        let started = std::time::Instant::now();
        let refused = if hung == "agent get" {
            is_unknown(d.activity("wS:p59Y"))
        } else {
            is_unknown(d.pane_liveness("wS:p59Y"))
        };
        assert!(refused, "a hang of `{hung}` is never read as gone or idle");
        assert!(started.elapsed() < std::time::Duration::from_secs(5));
    }
}

#[cfg(unix)]
#[test]
fn a_command_never_runs_past_the_operations_budget() {
    let mut fake = Fake::new("budget").env("FAKE_HERDR_HANG", "pane get");
    fake.config.timeout_ms = 30_000;
    fake.config.deadline = Some(std::time::Instant::now() + std::time::Duration::from_millis(800));
    let d = fake.driver();
    let started = std::time::Instant::now();
    assert!(
        is_unknown(d.pane_liveness("wS:p59Y")),
        "a hang past the budget is never read as gone"
    );
    assert!(
        started.elapsed() < std::time::Duration::from_secs(5),
        "the command outlived the budget: {:?}",
        started.elapsed()
    );
}

#[cfg(unix)]
#[test]
fn an_unreadable_answer_is_unknown() {
    let fake = Fake::new("garbled").env("FAKE_HERDR_GARBLE", "1");
    let d = fake.driver();
    assert!(is_unknown(d.activity("wS:p59Y")));
    assert!(is_unknown(d.process_info("wS:p59Y")));
    assert!(is_unknown(d.layout_geometry("wS:p59Y")));
    assert!(
        is_unknown(d.pane_liveness("wS:p59Y")),
        "unreadable is never read as gone"
    );
}

#[cfg(unix)]
#[test]
fn a_missing_pane_is_gone_only_when_herdr_says_so() {
    let fake = Fake::new("gone").env("FAKE_HERDR_PANE_GONE", "1");
    let d = fake.driver();
    assert_eq!(d.pane_liveness("wS:p59Y").unwrap(), PaneLiveness::Gone);
    assert!(is_unknown(d.activity("wS:p59Y")));
}

/// Raises the soft open-files limit to the hard one when it is below `needed`.
/// False, with the reason on stderr, only when the hard limit itself is below it.
#[cfg(target_os = "linux")]
fn allow_descriptors(needed: libc::rlim_t) -> bool {
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: getrlimit(2) into a local struct.
    let read = unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) };
    assert_eq!(read, 0, "getrlimit: {}", std::io::Error::last_os_error());
    if limit.rlim_max < needed {
        eprintln!(
            "skipped: needs {needed} open files, the hard RLIMIT_NOFILE is {}",
            limit.rlim_max
        );
        return false;
    }
    if limit.rlim_cur < needed {
        // The limit is process wide: raising it takes nothing from the tests running beside this one, so it stays raised.
        limit.rlim_cur = limit.rlim_max;
        // SAFETY: setrlimit(2) from a local struct; the hard limit is passed back unchanged.
        let raised = unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &limit) };
        assert_eq!(raised, 0, "setrlimit: {}", std::io::Error::last_os_error());
    }
    true
}

#[cfg(target_os = "linux")]
#[test]
fn commands_do_not_inherit_the_callers_descriptors() {
    // The highest copy below sits at 2048, so the limit must be at least one more.
    if !allow_descriptors(2049) {
        return;
    }
    let mut pipe = [0i32; 2];
    // SAFETY: plain pipe(2) into a two-int array.
    let made = unsafe { libc::pipe(pipe.as_mut_ptr()) };
    assert_eq!(made, 0, "pipe: {}", std::io::Error::last_os_error());
    // High, inheritable copies: low numbers collide with the shell's own script fd.
    // One of them sits above 2048: no caller descriptor reaches herdr, whatever its number.
    let copy = |fd: i32, min: i32| {
        // SAFETY: F_DUPFD on an open pipe end; the originals are closed right after.
        let new = unsafe { libc::fcntl(fd, libc::F_DUPFD, min) };
        assert!(
            new >= 0,
            "F_DUPFD to {min}: {}",
            std::io::Error::last_os_error()
        );
        new
    };
    let fds = [copy(pipe[0], 200), copy(pipe[1], 200), copy(pipe[1], 2048)];
    for fd in pipe {
        // SAFETY: closing a pipe end opened above.
        let closed = unsafe { libc::close(fd) };
        assert_eq!(closed, 0, "close: {}", std::io::Error::last_os_error());
    }
    assert!(
        fds[0] >= 200 && fds[1] >= 200 && fds[2] >= 2048,
        "descriptor limit too low for this test: {fds:?}"
    );
    let dir = scratch("fds");
    let dump = dir.join("fds");
    let fake = Fake::new("fds").env("FAKE_HERDR_FDS", &dump.to_string_lossy());
    fake.driver().tab_create("x", None, &[]).unwrap();
    let seen = std::fs::read_to_string(&dump).unwrap();
    let open: Vec<i32> = seen.lines().filter_map(|l| l.trim().parse().ok()).collect();
    for fd in fds {
        // SAFETY: closing a copy opened above.
        let closed = unsafe { libc::close(fd) };
        assert_eq!(closed, 0, "close: {}", std::io::Error::last_os_error());
    }
    let leaked: Vec<_> = fds.iter().filter(|fd| open.contains(fd)).collect();
    assert!(leaked.is_empty(), "leaked {leaked:?} into {open:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

// Herdr has no Windows build, so the driver declares no capability there and every operation is refused by name.
// The tests above that run a fake `herdr` shell script over its argv, its hangs and its answers are Unix only for the
// same reason (backlog row p-wjowxyjj5f); this one is what a Windows run proves.
#[cfg(windows)]
#[test]
fn windows_declares_nothing() {
    let d = HerdrDriver::new(HerdrConfig::new(fake_bin()));
    assert!(d.capabilities().is_empty());
    for refused in [
        d.tab_create("x", None, &[]).map(|_| ()),
        d.read_screen("p", None, None).map(|_| ()),
        d.server_incarnation().map(|_| ()),
    ] {
        match refused {
            Err(Refusal::Unsupported { detail, .. }) => assert!(
                detail.contains("not supported on this platform")
                    || detail.contains("no unix socket"),
                "{detail}"
            ),
            other => panic!("herdr is refused by name on Windows, got {other:?}"),
        }
    }
}

#[cfg(unix)]
mod incarnation {
    use super::*;
    use std::os::unix::net::UnixListener;
    use std::process::{Child, Command, Stdio};

    /// A listening socket held by another process, so the peer pid differs
    /// from the test's own.
    struct RemoteListener {
        child: Child,
    }

    impl RemoteListener {
        fn start(path: &Path) -> Self {
            let child = Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "herdr_driver_fake::incarnation::listener_helper",
                    "--nocapture",
                    "--test-threads=1",
                ])
                .env("TC_LISTEN", path)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap();
            let listener = RemoteListener { child };
            for _ in 0..500 {
                if path.exists() {
                    return listener;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            panic!("listener helper never bound {path:?}");
        }
    }

    impl Drop for RemoteListener {
        fn drop(&mut self) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }

    /// Run as a test, it returns at once. Started by `RemoteListener` with
    /// `TC_LISTEN` set, it listens on that path until killed.
    #[test]
    fn listener_helper() {
        let Some(path) = std::env::var_os("TC_LISTEN") else {
            return;
        };
        let _listener = UnixListener::bind(&path).unwrap();
        std::thread::sleep(std::time::Duration::from_secs(60));
    }

    fn fake_at(name: &str, socket: &Path) -> Fake {
        let mut fake = Fake::new(name);
        fake.config.socket_path = Some(socket.to_string_lossy().into_owned());
        fake
    }

    #[test]
    fn incarnation_is_the_socket_owner_identified_by_the_os() {
        let fake = Fake::new("inc");
        let sock = fake.dir.join("s");
        let _listener = UnixListener::bind(&sock).unwrap();
        let d = fake_at("inc2", &sock).driver();
        let got = d.server_incarnation().unwrap();

        let own = fgos_process::facts::self_identity().unwrap();
        assert_eq!(got.pid, std::process::id());
        assert_eq!(got.start_time, own.start_time);
        assert_eq!(got.boot_id, own.boot_id.unwrap_or_default());
        assert_eq!(got.pid_ns, own.pid_ns);
        assert_eq!(got.host, own.host);
        assert_eq!(got.endpoint, sock.to_string_lossy());
        // Asking again yields the same tuple.
        assert_eq!(d.server_incarnation().unwrap(), got);
    }

    #[test]
    fn endpoint_falls_back_to_status_server_when_none_is_given() {
        let fake = Fake::new("status");
        let sock = fake.dir.join("s");
        let _listener = UnixListener::bind(&sock).unwrap();
        let fake = fake.env("FAKE_HERDR_SOCKET", &sock.to_string_lossy());
        let got = fake.driver().server_incarnation().unwrap();
        assert_eq!(got.endpoint, sock.to_string_lossy());
        assert_eq!(got.pid, std::process::id());
    }

    #[test]
    fn an_unreachable_socket_is_unknown() {
        let fake = Fake::new("dead");
        let d = fake_at("dead2", &fake.dir.join("nobody-listens")).driver();
        assert!(is_unknown(d.server_incarnation()));
    }

    #[test]
    fn close_runs_when_the_incarnation_is_unchanged() {
        let fake = Fake::new("close-ok");
        let sock = fake.dir.join("s");
        let _listener = UnixListener::bind(&sock).unwrap();
        let fake = fake_at("close-ok2", &sock);
        let d = fake.driver();
        let inc = d.server_incarnation().unwrap();
        assert_eq!(d.pane_close("wS:p59Y", &inc).unwrap(), CloseOutcome::Closed);
        assert!(fake.calls().iter().any(|c| c == "pane close wS:p59Y"));
    }

    #[test]
    fn close_of_a_vanished_pane_reports_already_gone() {
        let fake = Fake::new("close-gone");
        let sock = fake.dir.join("s");
        let _listener = UnixListener::bind(&sock).unwrap();
        let fake = fake_at("close-gone2", &sock).env("FAKE_HERDR_PANE_GONE", "1");
        let d = fake.driver();
        let inc = d.server_incarnation().unwrap();
        assert_eq!(
            d.pane_close("wS:p59Y", &inc).unwrap(),
            CloseOutcome::AlreadyGone
        );
    }

    #[test]
    fn close_is_refused_when_the_expected_incarnation_is_not_the_live_one() {
        let fake = Fake::new("close-stale");
        let sock = fake.dir.join("s");
        let _listener = UnixListener::bind(&sock).unwrap();
        let fake = fake_at("close-stale2", &sock);
        let d = fake.driver();
        let mut stale: ServerIncarnation = d.server_incarnation().unwrap();
        stale.pid += 1;
        assert!(is_unknown(d.pane_close("wS:p59Y", &stale)));
        assert!(
            !fake.calls().iter().any(|c| c.starts_with("pane close")),
            "a stale incarnation must not reach herdr"
        );
    }

    #[test]
    fn a_server_swapped_while_closing_is_unknown() {
        let dir = scratch("swap");
        let (first, second) = (dir.join("a"), dir.join("b"));
        let _a = RemoteListener::start(&first);
        let _b = RemoteListener::start(&second);
        let mut fake = Fake::new("swap");
        fake.config.socket_path = Some(first.to_string_lossy().into_owned());
        let fake = fake.env(
            "FAKE_HERDR_ON_CLOSE",
            &format!("mv -f {} {}", second.display(), first.display()),
        );
        let d = fake.driver();
        let before = d.server_incarnation().unwrap();
        assert_ne!(before.pid, std::process::id());

        let outcome = d.pane_close("wS:p59Y", &before);
        assert!(
            is_unknown(outcome),
            "the other server answered after the close; nothing may be called closed"
        );
        assert!(
            fake.calls().iter().any(|c| c == "pane close wS:p59Y"),
            "the close itself was issued once"
        );
        assert_eq!(
            fake.calls()
                .iter()
                .filter(|c| c.starts_with("pane close"))
                .count(),
            1,
            "never closed a second time"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn each_operation_runs_a_fixed_number_of_herdr_commands() {
        use fgos_terminal_control::port::{AllocateRequest, Display, Disposition, LaunchSpec};

        let fake = Fake::new("count");
        let sock = fake.dir.join("s");
        let _listener = UnixListener::bind(&sock).unwrap();
        let fake = fake_at("count2", &sock)
            .env("FAKE_HERDR_FOREGROUND", "shell")
            .env("FAKE_HERDR_SHELL_PID", &std::process::id().to_string());
        let driver = fake.driver();
        let core = Core::new(&driver, &MeasuredSplit, core_config(&fake));
        let allocate = |key: &str| AllocateRequest {
            key: key.into(),
            group_key: "g".into(),
            display: Display {
                title: Some(key.into()),
                ..Default::default()
            },
            group_size: None,
            cwd: None,
            env: Default::default(),
        };
        let spec = LaunchSpec {
            command: "true".into(),
            args: vec![],
            cwd: "/".into(),
            env: Default::default(),
            expect: None,
        };
        // Commands herdr was asked to run by one operation; the probe at construction is not counted.
        let ran = |op: &dyn Fn()| {
            let before = fake.calls().len();
            op();
            fake.calls().len() - before
        };

        let counts = [
            (
                "capabilities",
                ran(&|| drop(core.capabilities(CapabilitiesAsk::default()))),
            ),
            (
                "capabilities naming an anchor pane",
                ran(&|| {
                    drop(core.capabilities(CapabilitiesAsk {
                        anchor_pane: Some("wS:p59X"),
                        ..Default::default()
                    }))
                }),
            ),
            (
                "allocate into a new tab",
                ran(&|| drop(core.allocate(&allocate("k1")).unwrap())),
            ),
            (
                "allocate beside a live pane",
                ran(&|| drop(core.allocate(&allocate("k2")).unwrap())),
            ),
            (
                "allocate beside two live panes",
                ran(&|| drop(core.allocate(&allocate("k5")).unwrap())),
            ),
            (
                "allocate beside three live panes",
                ran(&|| drop(core.allocate(&allocate("k6")).unwrap())),
            ),
            (
                "allocate beside four live panes",
                ran(&|| drop(core.allocate(&allocate("k7")).unwrap())),
            ),
            (
                "attach",
                ran(&|| drop(core.attach("k3", "wS:p59Z", Some("g3"), None).unwrap())),
            ),
            (
                "launch refused for an attached pane",
                ran(&|| drop(core.launch("k3", &spec).unwrap_err())),
            ),
            (
                "send refused at a shell",
                ran(&|| drop(core.send("k1", Some("hello"), None, false).unwrap())),
            ),
            (
                "read",
                ran(&|| drop(core.read("k1", Some(5), None).unwrap())),
            ),
            ("inspect", ran(&|| drop(core.inspect("k1", false)))),
            (
                "label",
                ran(&|| {
                    core.label(
                        "k1",
                        &Display {
                            title: Some("renamed".into()),
                            ..Default::default()
                        },
                    )
                    .unwrap()
                }),
            ),
            (
                "capabilities asking for the agent facts",
                ran(&|| {
                    drop(core.capabilities(CapabilitiesAsk {
                        agents: true,
                        ..Default::default()
                    }))
                }),
            ),
            (
                "reconcile-scan over six records",
                ran(&|| drop(core.reconcile_scan(0).unwrap())),
            ),
            (
                "release close",
                ran(&|| drop(core.release("k2", Disposition::Close, None).unwrap())),
            ),
        ];
        assert_eq!(
            counts,
            [
                ("capabilities", 0),
                ("capabilities naming an anchor pane", 1),
                ("allocate into a new tab", 2),
                ("allocate beside a live pane", 6),
                ("allocate beside two live panes", 7),
                ("allocate beside three live panes", 8),
                ("allocate beside four live panes", 9),
                ("attach", 3),
                ("launch refused for an attached pane", 1),
                ("send refused at a shell", 2),
                ("read", 2),
                ("inspect", 3),
                ("label", 2),
                (
                    "capabilities asking for the agent facts",
                    ran(&|| drop(core.capabilities(CapabilitiesAsk {
                        agents: true,
                        ..Default::default()
                    })))
                ),
                ("reconcile-scan over six records", 12),
                ("release close", 2),
            ],
        );
    }

    #[test]
    fn a_brief_sent_to_a_pane_whose_shell_holds_the_foreground_is_not_typed_and_nothing_runs() {
        use fgos_terminal_control::port::{AllocateRequest, Display, SendOutcome};

        let fake = Fake::new("shell-fg");
        let sock = fake.dir.join("s");
        let _listener = UnixListener::bind(&sock).unwrap();
        // The pane's shell is its only foreground process, and this fake's shell runs what is typed at it.
        let fake = fake_at("shell-fg2", &sock).env("FAKE_HERDR_FOREGROUND", "shell");
        let driver = fake.driver();
        let core = Core::new(&driver, &MeasuredSplit, core_config(&fake));
        core.allocate(&AllocateRequest {
            key: "k".into(),
            group_key: "g".into(),
            display: Display {
                title: Some("shell-fg".into()),
                ..Default::default()
            },
            group_size: None,
            cwd: None,
            env: Default::default(),
        })
        .unwrap();

        let typed = fake.dir.join("typed");
        let prompted = fake.dir.join("prompted");
        let brief = |marker: &Path| {
            format!(
                "# Brief 1\n\nWrite it as `touch {}` first, then rename it.\n",
                marker.display()
            )
        };
        for (marker, submit) in [(&typed, false), (&prompted, true)] {
            match core.send("k", Some(&brief(marker)), None, submit).unwrap() {
                SendOutcome::ForegroundNotAgent { reason } => assert!(reason.contains("shell"), "{reason}"),
                other => panic!("a shell in the foreground must refuse the send (submit {submit}), got {other:?}"),
            }
        }
        assert!(matches!(
            core.send("k", None, Some(&["Enter".to_string()]), false)
                .unwrap(),
            SendOutcome::ForegroundNotAgent { .. }
        ));
        let sends: Vec<String> = fake
            .calls()
            .into_iter()
            .filter(|c| c.starts_with("pane send") || c.starts_with("agent prompt"))
            .collect();
        assert!(
            sends.is_empty(),
            "nothing may be typed at the shell: {sends:?}"
        );
        assert!(
            !typed.exists() && !prompted.exists(),
            "the backtick span ran"
        );

        // The control: the same text typed past the core reaches this pane's shell, and the span runs.
        let control = fake.dir.join("control");
        driver
            .send_text("wS:p59X", &brief(&control), false)
            .unwrap();
        assert!(
            control.exists(),
            "the fake's shell must run typed text, or the check above proves nothing"
        );
    }

    #[test]
    fn read_recent_and_type_text_resolve_allocated_key() {
        use fgos_terminal_control::port::{AllocateRequest, Display};

        let fake = Fake::new("resolve-key");
        let sock = fake.dir.join("s");
        let _listener = UnixListener::bind(&sock).unwrap();
        let fake = fake_at("resolve-key2", &sock);
        let driver = fake.driver();
        let core = Core::new(&driver, &MeasuredSplit, core_config(&fake));

        core.allocate(&AllocateRequest {
            key: "my-slot".into(),
            group_key: "my-group".into(),
            display: Display {
                title: Some("slot-title".into()),
                ..Default::default()
            },
            group_size: None,
            cwd: None,
            env: Default::default(),
        })
        .unwrap();

        let screen = core.read_recent("my-slot", 50).unwrap();
        assert_eq!(screen, "line one\nline two\n");

        core.type_text("my-slot", "hello via key").unwrap();

        let calls = fake.calls();
        assert!(
            calls
                .iter()
                .any(|c| c == "pane send-text wS:p59X hello via key"),
            "calls should include send-text for resolved pane: {calls:?}"
        );
    }
}

#[cfg(unix)]
#[test]
fn a_session_without_a_workspace_gets_one_and_its_root_pane_is_the_first_pane() {
    let fake = Fake::new("no-workspace").env("FAKE_HERDR_NO_WORKSPACE", "1");
    let created = fake
        .driver()
        .tab_create("lead-1", Some("/work"), &[])
        .unwrap();
    assert_eq!(
        (created.tab_id.as_str(), created.pane_id.as_str()),
        ("wS:tF9", "wS:p59X")
    );
    let calls: Vec<String> = fake.calls().into_iter().skip(2).collect();
    assert_eq!(
        calls,
        [
            "tab create --label lead-1 --no-focus --cwd /work",
            "workspace create --label lead-1 --no-focus --cwd /work",
            "tab rename wS:tF9 lead-1",
        ]
    );
}

#[cfg(unix)]
#[test]
fn a_screen_comes_back_as_plain_text_or_in_the_envelope_and_a_failure_is_named() {
    let plain = Fake::new("read-plain");
    assert_eq!(
        plain
            .driver()
            .read_screen("wS:p59Y", Some(60), None)
            .unwrap(),
        "line one\nline two\n"
    );
    assert!(plain
        .calls()
        .iter()
        .any(|c| c == "pane read wS:p59Y --lines 60"));

    let enveloped = Fake::new("read-json").env("FAKE_HERDR_READ_JSON", "1");
    assert_eq!(
        enveloped
            .driver()
            .read_screen("wS:p59Y", None, None)
            .unwrap(),
        "enveloped screen"
    );

    let failing = Fake::new("read-fail").env("FAKE_HERDR_PANE_GONE", "1");
    match failing.driver().read_screen("wS:p59Y", None, None) {
        Err(Refusal::Unknown { reason }) => assert!(reason.contains("pane_not_found"), "{reason}"),
        other => panic!("a failed read must be a named refusal, got {other:?}"),
    }
}

#[cfg(unix)]
#[test]
fn a_pane_with_no_recognised_agent_answers_unknown_state_while_a_failed_read_stays_a_refusal() {
    let none = Fake::new("no-agent").env("FAKE_HERDR_AGENT_NOT_FOUND", "1");
    let activity = none.driver().activity("wS:p59Y").unwrap();
    assert_eq!((activity.state.as_str(), activity.agent), ("unknown", None));

    let failing = Fake::new("agent-get-garbled").env("FAKE_HERDR_GARBLE", "1");
    assert!(
        is_unknown(failing.driver().activity("wS:p59Y")),
        "an unreadable answer is not \"no agent\""
    );
}

#[cfg(unix)]
#[test]
fn capabilities_say_whether_the_named_anchor_pane_resolves() {
    let anchor = |fake: &Fake, named: Option<&str>| {
        let driver = fake.driver();
        let report =
            Core::new(&driver, &MeasuredSplit, core_config(fake)).capabilities(CapabilitiesAsk {
                anchor_pane: named,
                ..Default::default()
            });
        report.anchor_pane
    };
    let live = Fake::new("anchor-live");
    assert_eq!(anchor(&live, None), AnchorPane::Absent);
    assert_eq!(anchor(&live, Some("wS:p59X")), AnchorPane::Resolved);
    assert!(
        live.calls()
            .iter()
            .filter(|c| c.starts_with("pane get"))
            .count()
            == 1,
        "only the named pane is asked about"
    );

    let gone = Fake::new("anchor-gone").env("FAKE_HERDR_PANE_GONE", "1");
    assert!(
        matches!(anchor(&gone, Some("ghost")), AnchorPane::Unresolvable { reason } if reason.contains("ghost"))
    );

    let absent = HerdrDriver::new(HerdrConfig::new("/no/such/herdr"));
    let report =
        Core::new(&absent, &MeasuredSplit, core_config(&live)).capabilities(CapabilitiesAsk {
            anchor_pane: Some("wS:p59X"),
            ..Default::default()
        });
    assert!(
        matches!(report.anchor_pane, AnchorPane::Unresolvable { reason } if reason.contains("not found")),
        "no herdr runs, and the pane is not claimed to resolve"
    );
}

#[cfg(unix)]
#[test]
fn agent_kinds_and_integrations_come_from_herdrs_own_text_and_are_unknown_when_it_cannot_be_read() {
    let ask = |fake: &Fake| {
        let driver = fake.driver();
        let report =
            Core::new(&driver, &MeasuredSplit, core_config(fake)).capabilities(CapabilitiesAsk {
                agents: true,
                ..Default::default()
            });
        report.agents.expect("asked for")
    };
    let fake = Fake::new("agents");
    let facts = ask(&fake);
    assert_eq!(
        facts.kinds.unwrap(),
        ["pi", "claude", "codex", "agy", "gemini"]
    );
    assert_eq!(
        facts.integrations.unwrap().get("codex").map(String::as_str),
        Some("outdated")
    );
    assert!(
        fake.calls().ends_with(&[
            "agent start --help".to_string(),
            "integration status".to_string()
        ]),
        "{:?}",
        fake.calls()
    );

    assert_eq!(
        ask(&Fake::new("agents-garbled").env("FAKE_HERDR_GARBLE", "1")),
        AgentFacts::default()
    );
    let driver = HerdrDriver::new(HerdrConfig::new("/no/such/herdr"));
    assert_eq!(
        driver.agent_facts(),
        AgentFacts::default(),
        "an absent herdr is asked nothing"
    );
}

#[cfg(unix)]
#[test]
fn read_recent_caps_lines_at_max_recent_lines() {
    let fake = Fake::new("read-recent-cap");
    let driver = fake.driver();
    let core = Core::new(&driver, &MeasuredSplit, core_config(&fake));

    let requested_lines = MAX_RECENT_LINES + 500;
    let res = core.read_recent("wS:p59Y", requested_lines);
    assert!(res.is_ok(), "read_recent failed: {res:?}");

    let calls = fake.calls();
    let read_call = calls
        .iter()
        .find(|c| c.starts_with("pane read wS:p59Y"))
        .expect("herdr pane read should be called");

    assert!(
        read_call.contains(&format!("--lines {MAX_RECENT_LINES}")),
        "lines argument must be capped at {MAX_RECENT_LINES}, got: {read_call}"
    );
    assert!(
        !read_call.contains(&format!("--lines {requested_lines}")),
        "lines argument must not contain uncapped {requested_lines}, got: {read_call}"
    );
    assert!(
        read_call.contains("--source recent"),
        "must request recent source, got: {read_call}"
    );
}

#[cfg(unix)]
#[test]
fn read_recent_returns_trailing_lines_in_order() {
    let expected_screen = "line 1: oldest\nline 2: middle\nline 3: newest\n";
    let fake = Fake::new("read-recent-order").env("FAKE_HERDR_SCREEN", expected_screen);
    let driver = fake.driver();
    let core = Core::new(&driver, &MeasuredSplit, core_config(&fake));

    let screen = core.read_recent("wS:p59Y", 3).unwrap();
    assert_eq!(screen, expected_screen);
    let lines: Vec<&str> = screen.lines().collect();
    assert_eq!(
        lines,
        vec!["line 1: oldest", "line 2: middle", "line 3: newest"],
        "lines must preserve order"
    );
}

#[test]
fn missing_capability_returns_unsupported_refusal() {
    let absent_driver = HerdrDriver::new(HerdrConfig::new("/nonexistent/herdr-bin"));
    let fake = Fake::new("missing-caps");
    let core = Core::new(&absent_driver, &MeasuredSplit, core_config(&fake));

    let read_res = core.read_recent("wS:p59Y", 50);
    assert!(
        is_unsupported(read_res.clone()),
        "read_recent on driver without read.screen must return Unsupported, got {read_res:?}"
    );
    assert!(!matches!(read_res, Ok(s) if s.is_empty()));

    let type_res = core.type_text("wS:p59Y", "test text");
    assert!(
        is_unsupported(type_res),
        "type_text on driver without send.text must return Unsupported"
    );

    assert!(is_unsupported(absent_driver.read_screen(
        "wS:p59Y",
        Some(50),
        Some("recent")
    )));
    assert!(is_unsupported(absent_driver.send_text(
        "wS:p59Y",
        "test text",
        false
    )));

    struct StrippedDriver<'a> {
        inner: &'a HerdrDriver,
        stripped: &'static str,
    }

    impl<'a> TerminalDriver for StrippedDriver<'a> {
        fn name(&self) -> &'static str {
            self.inner.name()
        }
        fn capabilities(&self) -> Vec<&'static str> {
            self.inner
                .capabilities()
                .into_iter()
                .filter(|&c| c != self.stripped)
                .collect()
        }
        fn server_incarnation(&self) -> DriverResult<ServerIncarnation> {
            self.inner.server_incarnation()
        }
        fn tab_create(
            &self,
            label: &str,
            cwd: Option<&str>,
            env: &[(String, String)],
        ) -> DriverResult<CreatedPane> {
            self.inner.tab_create(label, cwd, env)
        }
        fn pane_split(
            &self,
            anchor_pane: &str,
            direction: Direction,
            ratio: f64,
            cwd: Option<&str>,
            env: &[(String, String)],
        ) -> DriverResult<CreatedPane> {
            self.inner
                .pane_split(anchor_pane, direction, ratio, cwd, env)
        }
        fn pane_close(
            &self,
            pane: &str,
            expected: &ServerIncarnation,
        ) -> DriverResult<CloseOutcome> {
            self.inner.pane_close(pane, expected)
        }
        fn pane_liveness(&self, pane: &str) -> DriverResult<PaneLiveness> {
            self.inner.pane_liveness(pane)
        }
        fn pane_run(&self, pane: &str, command_line: &str) -> DriverResult<()> {
            self.inner.pane_run(pane, command_line)
        }
        fn send_text(&self, pane: &str, text: &str, submit: bool) -> DriverResult<()> {
            if self.stripped == "send.text" {
                Err(Refusal::Unsupported {
                    capability: "send.text".into(),
                    detail: "stripped".into(),
                })
            } else {
                self.inner.send_text(pane, text, submit)
            }
        }
        fn send_keys(&self, pane: &str, keys: &[String]) -> DriverResult<()> {
            self.inner.send_keys(pane, keys)
        }
        fn read_screen(
            &self,
            pane: &str,
            lines: Option<u32>,
            source: Option<&str>,
        ) -> DriverResult<String> {
            if self.stripped == "read.screen" {
                Err(Refusal::Unsupported {
                    capability: "read.screen".into(),
                    detail: "stripped".into(),
                })
            } else {
                self.inner.read_screen(pane, lines, source)
            }
        }
        fn process_info(&self, pane: &str) -> DriverResult<ProcessInfo> {
            self.inner.process_info(pane)
        }
        fn activity(&self, pane: &str) -> DriverResult<Activity> {
            self.inner.activity(pane)
        }
        fn label_pane(&self, pane: &str, label: &str) -> DriverResult<()> {
            self.inner.label_pane(pane, label)
        }
        fn layout_geometry(&self, pane: &str) -> DriverResult<TabGeometry> {
            self.inner.layout_geometry(pane)
        }
    }

    let fake_normal = Fake::new("stripped-test");
    let normal_driver = fake_normal.driver();

    let no_read = StrippedDriver {
        inner: &normal_driver,
        stripped: "read.screen",
    };
    let core_no_read = Core::new(&no_read, &MeasuredSplit, core_config(&fake_normal));
    let read_res2 = core_no_read.read_recent("wS:p59Y", 20);
    assert!(is_unsupported(read_res2.clone()));
    assert!(!matches!(read_res2, Ok(s) if s.is_empty()));

    let no_send = StrippedDriver {
        inner: &normal_driver,
        stripped: "send.text",
    };
    let core_no_send = Core::new(&no_send, &MeasuredSplit, core_config(&fake_normal));
    let type_res2 = core_no_send.type_text("wS:p59Y", "test text");
    assert!(is_unsupported(type_res2));
}

#[cfg(unix)]
#[test]
fn type_text_sends_text_exactly_once_via_pane_send_text() {
    let fake = Fake::new("type-text-once");
    let driver = fake.driver();
    let core = Core::new(&driver, &MeasuredSplit, core_config(&fake));

    let typed = "git status";
    core.type_text("wS:p59Y", typed).unwrap();

    let calls = fake.calls();
    let send_calls: Vec<&String> = calls
        .iter()
        .filter(|c| c.starts_with("pane send-text"))
        .collect();
    assert_eq!(
        send_calls.len(),
        1,
        "type_text must send text exactly once via pane send-text, got calls: {calls:?}"
    );
    assert_eq!(send_calls[0], &format!("pane send-text wS:p59Y {typed}"));
    assert!(
        !calls.iter().any(|c| c.starts_with("agent prompt")),
        "type_text must not call agent prompt: {calls:?}"
    );
}
