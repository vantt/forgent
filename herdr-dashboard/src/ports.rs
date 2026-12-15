use std::io;
use std::time::Duration;

use crate::app::App;

/// Domain-level input the render adapter translates real terminal events
/// into — the domain and `main.rs`'s event loop never see a
/// `crossterm::event::KeyCode` directly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiEvent {
    /// Scrolls the NEED ANSWER box up one line.
    Up,
    /// Scrolls the NEED ANSWER box down one line.
    Down,
    Quit,
}

/// (b2) TUI render-framework seam (tsk-3t9 D1) — owns the terminal's
/// lifecycle (init/teardown) and the domain-to-widget conversion (D2: the
/// adapter, not `App`, holds any ratatui-specific state).
pub trait TerminalUi {
    fn draw(&mut self, app: &mut App) -> io::Result<()>;
    fn poll_event(&mut self, app: &App, timeout: Duration) -> io::Result<Option<UiEvent>>;
}
