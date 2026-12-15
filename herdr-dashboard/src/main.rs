use std::io;
use std::time::{Duration, Instant};

use herdr_dashboard::app::App;
use herdr_dashboard::layout;
use herdr_dashboard::ports::{TerminalUi, UiEvent};
use herdr_dashboard::ui::RatatuiTerminalUi;
use herdr_fgos_common::fgos::FgosCliSource;
use herdr_fgos_common::ports::QuestionSource;

/// Same poll cadence as the existing STR40 bash cockpit's dashboard pane.
const POLL_INTERVAL: Duration = Duration::from_secs(5);

/// Main fgOS checkout (never a linked worktree's own checkout), resolved from
/// the cwd through the Git component's Inspect topology.
fn main_checkout_root() -> io::Result<std::path::PathBuf> {
    let cwd = std::env::current_dir()?;
    let (_, repo) = fgos_git::GitDriver::open_at(&cwd)
        .map_err(|e| io::Error::other(format!("git repository read refused: {}", e.cause)))?
        .ok_or_else(|| io::Error::other(format!("not a git repository: {}", cwd.display())))?;
    Ok(repo.trusted_main_root().to_path_buf())
}

fn main() -> io::Result<()> {
    let root = main_checkout_root();

    // tsk-3i3 D2/D3: before touching the terminal at all, check whether a
    // `fg:cockpit` tab already exists for this workspace. If so, hand off
    // to it and close this (now-redundant) tab instead of ever rendering
    // a second dashboard. Absent HERDR_WORKSPACE_ID/HERDR_TAB_ID (outside
    // a real herdr-managed pane, e.g. local dev/test) just skips this.
    let mut cockpit_error: Option<String> = None;
    if let (Ok(workspace_id), Ok(tab_id)) = (
        std::env::var("HERDR_WORKSPACE_ID"),
        std::env::var("HERDR_TAB_ID"),
    ) {
        match layout::ensure_cockpit_tab(&layout::herdr_bin(), &workspace_id, &tab_id) {
            Ok(true) => return Ok(()), // handed off to the existing cockpit tab
            Ok(false) => {}            // this tab is now the cockpit tab
            Err(err) => cockpit_error = Some(format!("could not ensure dashboard's own cockpit tab: {err}")),
        }
    }

    let mut ui = RatatuiTerminalUi::init()?;

    let mut app = App::empty();
    if let Some(err) = cockpit_error {
        app.last_error = Some(err);
    }
    let source: Option<FgosCliSource> = match &root {
        Ok(root) => Some(FgosCliSource { root: root.clone() }),
        Err(err) => {
            app.last_error = Some(format!("could not resolve fgOS repo root: {err}"));
            None
        }
    };
    if let Some(source) = &source {
        app.refresh_from_fgos(source);
    }

    let result = run(
        &mut ui,
        &mut app,
        source.as_ref().map(|s| s as &dyn QuestionSource),
        POLL_INTERVAL,
    );

    ui.teardown()?;

    result
}

fn run(
    ui: &mut impl TerminalUi,
    app: &mut App,
    source: Option<&dyn QuestionSource>,
    poll_interval: Duration,
) -> io::Result<()> {
    let mut last_poll = Instant::now();
    loop {
        ui.draw(app)?;

        if let Some(event) = ui.poll_event(app, Duration::from_millis(250))? {
            match event {
                UiEvent::Quit => return Ok(()),
                UiEvent::Down => app.scroll_need_answer_down(),
                UiEvent::Up => app.scroll_need_answer_up(),
            }
        }

        if last_poll.elapsed() >= poll_interval {
            if let Some(source) = source {
                app.refresh_from_fgos(source);
            }
            last_poll = Instant::now();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    use herdr_fgos_common::fgos::{FgosError, NeedAnswerRow};

    struct CountingSource {
        calls: Cell<u32>,
    }

    impl QuestionSource for CountingSource {
        fn fetch_need_answer(&self) -> Result<Vec<NeedAnswerRow>, FgosError> {
            self.calls.set(self.calls.get() + 1);
            Ok(Vec::new())
        }
    }

    struct QuitAfterOneTick {
        calls: Cell<u32>,
    }

    impl TerminalUi for QuitAfterOneTick {
        fn draw(&mut self, _app: &mut App) -> io::Result<()> {
            Ok(())
        }

        fn poll_event(&mut self, _app: &App, _timeout: Duration) -> io::Result<Option<UiEvent>> {
            let n = self.calls.get();
            self.calls.set(n + 1);
            Ok(if n == 0 { None } else { Some(UiEvent::Quit) })
        }
    }

    /// The poll tick re-reads the question source, and Quit ends the loop.
    #[test]
    fn the_poll_tick_refreshes_the_question_source() {
        let mut ui = QuitAfterOneTick { calls: Cell::new(0) };
        let mut app = App::empty();
        let source = CountingSource { calls: Cell::new(0) };

        // `Duration::ZERO` — `last_poll.elapsed() >= poll_interval` is
        // true on the very first loop iteration, no real sleeping needed.
        run(&mut ui, &mut app, Some(&source), Duration::ZERO)
            .expect("run should exit cleanly on Quit");

        assert_eq!(source.calls.get(), 1);
        assert!(app.last_error.is_none());
    }
}
