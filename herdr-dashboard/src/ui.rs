use std::io;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::{Frame, Terminal};

use crate::app::App;
use crate::ports::{TerminalUi as TerminalUiPort, UiEvent};

/// The render-framework adapter (tsk-3t9 D1): owns the ratatui `Terminal`
/// and its raw-mode/alternate-screen lifecycle. `draw`'s free-function
/// signature below stays `(frame, app)` — `tests/render_smoke.rs` calls it
/// directly.
pub struct RatatuiTerminalUi {
    terminal: Terminal<CrosstermBackend<io::Stdout>>,
}

impl RatatuiTerminalUi {
    pub fn init() -> io::Result<Self> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen)?;
        let backend = CrosstermBackend::new(stdout);
        let terminal = Terminal::new(backend)?;
        Ok(Self { terminal })
    }

    pub fn teardown(mut self) -> io::Result<()> {
        disable_raw_mode()?;
        execute!(self.terminal.backend_mut(), LeaveAlternateScreen)?;
        self.terminal.show_cursor()
    }
}

impl TerminalUiPort for RatatuiTerminalUi {
    fn draw(&mut self, app: &mut App) -> io::Result<()> {
        self.terminal.draw(|frame| draw(frame, app))?;
        Ok(())
    }

    /// Translates a raw crossterm key event into the domain-level
    /// `UiEvent` the event loop (`main.rs`) actually matches on — no
    /// `crossterm` type crosses this port's boundary.
    fn poll_event(&mut self, _app: &App, timeout: Duration) -> io::Result<Option<UiEvent>> {
        if !event::poll(timeout)? {
            return Ok(None);
        }
        let Event::Key(key) = event::read()? else {
            return Ok(None);
        };
        if key.kind != KeyEventKind::Press {
            return Ok(None);
        }
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            return Ok(Some(UiEvent::Quit));
        }
        Ok(match key.code {
            KeyCode::Char('q') | KeyCode::Esc => Some(UiEvent::Quit),
            KeyCode::Down | KeyCode::Char('j') => Some(UiEvent::Down),
            KeyCode::Up | KeyCode::Char('k') => Some(UiEvent::Up),
            _ => None,
        })
    }
}

pub fn draw(frame: &mut Frame, app: &mut App) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(frame.area());

    draw_need_answer_box(frame, app, rows[0]);

    let status = if let Some(err) = &app.last_error {
        Paragraph::new(format!("fgos poll error: {err}")).style(Style::default().fg(Color::Red))
    } else {
        Paragraph::new("↑/↓ scroll · answer: fgos questions answer <id> · q/Esc: quit")
    };
    frame.render_widget(status, rows[1]);
}

/// NEED ANSWER box: one line per open question of the owner-question
/// store, tagged with the store's state word (`[open]` magenta, any other
/// state dim).
fn draw_need_answer_box(frame: &mut Frame, app: &App, area: Rect) {
    let rows: Vec<Line> = app
        .need_answer
        .iter()
        .map(|question| {
            let color = if question.state == "open" {
                Color::Magenta
            } else {
                Color::DarkGray
            };
            Line::from(vec![
                Span::styled(format!("[{}]", question.state), Style::default().fg(color)),
                Span::raw(format!(" {}  {}", question.id, question.title)),
            ])
        })
        .collect();
    let body = if rows.is_empty() {
        Paragraph::new("(empty)")
    } else {
        Paragraph::new(rows).scroll((app.need_answer_scroll, 0))
    };
    frame.render_widget(
        body.block(
            Block::default()
                .borders(Borders::ALL)
                .title(Span::styled(
                    format!("NEED ANSWER ({})", app.need_answer.len()),
                    Style::default().add_modifier(Modifier::BOLD),
                )),
        ),
        area,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::backend::TestBackend;

    /// tsk-417 D3: the NEED ANSWER box renders its title with the row
    /// count, and each question as its state tag, id and headline.
    #[test]
    fn need_answer_box_renders_each_question_with_its_state_tag() {
        let mut app = App::mock();
        let backend = TestBackend::new(120, 20);
        let mut terminal = Terminal::new(backend).expect("terminal init");
        terminal
            .draw(|frame| draw(frame, &mut app))
            .expect("draw should not panic");
        let buffer = terminal.backend().buffer();
        let content: String = buffer.content().iter().map(|cell| cell.symbol()).collect();
        assert!(content.contains("NEED ANSWER (2)"), "{content}");
        assert!(content.contains("[open] q-t4msjydzwk  Which store do we use?"), "{content}");
        assert!(content.contains("[defaulted] q-abc1234567"), "{content}");
    }
}
