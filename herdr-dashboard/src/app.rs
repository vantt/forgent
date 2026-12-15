use herdr_fgos_common::fgos::NeedAnswerRow;
use herdr_fgos_common::ports::QuestionSource;

pub struct App {
    /// NEED ANSWER box rows: the owner-question store's open questions.
    pub need_answer: Vec<NeedAnswerRow>,
    /// Scroll offset (lines) into the NEED ANSWER box's `Paragraph`
    /// (tsk-3wl D1) — this box has no row-select, only scroll.
    pub need_answer_scroll: u16,
    pub last_error: Option<String>,
}

impl App {
    pub fn empty() -> Self {
        Self {
            need_answer: Vec::new(),
            need_answer_scroll: 0,
            last_error: None,
        }
    }

    /// Up/Down scroll the box by one line, clamped so the offset never
    /// runs past the last row (scrolling further would just show blank
    /// space).
    pub fn scroll_need_answer_down(&mut self) {
        let max = self.need_answer.len().saturating_sub(1) as u16;
        self.need_answer_scroll = (self.need_answer_scroll + 1).min(max);
    }

    pub fn scroll_need_answer_up(&mut self) {
        self.need_answer_scroll = self.need_answer_scroll.saturating_sub(1);
    }

    /// Fake/hardcoded rows — kept only for offline rendering smoke tests;
    /// the running binary uses `refresh_from_fgos` instead.
    pub fn mock() -> Self {
        Self {
            need_answer: vec![
                NeedAnswerRow {
                    id: "q-t4msjydzwk".into(),
                    title: "Which store do we use?".into(),
                    state: "open".into(),
                },
                NeedAnswerRow {
                    id: "q-abc1234567".into(),
                    title: "Keep the old board?".into(),
                    state: "defaulted".into(),
                },
            ],
            need_answer_scroll: 0,
            last_error: None,
        }
    }

    /// Re-reads the NEED ANSWER rows through the `QuestionSource` port.
    /// On a poll failure, the previous rows are left untouched and the
    /// failure is surfaced via `last_error` — a transient CLI hiccup must
    /// never blank an already-populated dashboard.
    pub fn refresh_from_fgos(&mut self, source: &dyn QuestionSource) {
        match source.fetch_need_answer() {
            Ok(rows) => {
                self.need_answer = rows;
                self.last_error = None;
            }
            Err(err) => self.last_error = Some(err.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use herdr_fgos_common::fgos::FgosError;

    struct FailingSource;

    impl QuestionSource for FailingSource {
        fn fetch_need_answer(&self) -> Result<Vec<NeedAnswerRow>, FgosError> {
            Err(FgosError::ExitStatus("questions failed".into()))
        }
    }

    /// A failed poll keeps the rows already on screen and shows the error.
    #[test]
    fn a_failed_poll_keeps_the_rows_and_records_the_error() {
        let mut app = App::mock();
        app.refresh_from_fgos(&FailingSource);
        assert_eq!(app.need_answer.len(), 2, "a failed poll must not blank the box");
        let err = app.last_error.expect("an error should be recorded");
        assert!(err.contains("questions failed"), "{err}");
    }

    /// tsk-3wl D1: scroll offset moves by one line per Up/Down, clamped at
    /// both ends (never negative via `saturating_sub`, never past the last
    /// row).
    #[test]
    fn need_answer_scroll_clamps_at_both_ends() {
        let mut app = App::mock();
        assert_eq!(app.need_answer_scroll, 0);
        app.scroll_need_answer_up();
        assert_eq!(app.need_answer_scroll, 0, "never goes negative");
        app.scroll_need_answer_down();
        assert_eq!(app.need_answer_scroll, 1);
        app.scroll_need_answer_down();
        assert_eq!(app.need_answer_scroll, 1, "clamped at len - 1");
        app.scroll_need_answer_up();
        assert_eq!(app.need_answer_scroll, 0);
    }
}
