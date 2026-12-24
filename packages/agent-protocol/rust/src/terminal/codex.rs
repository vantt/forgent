use super::{bottom_lines, common::has_paste_chip, ComposerState, ExitCommand, Profile};
use crate::Inspection;

/// `/quit` leaves (the thread stays in codex's daemon). Text then Enter sent
/// back to back reads as a paste, so the gap before Enter is longer here. A
/// long typed brief still loses its first Enters to the paste handling, so the
/// brief goes through the prompt door (bracketed paste plus submit) instead.
pub const PROFILE: Profile = Profile {
    cli: "codex",
    exit: ExitCommand::Text("/quit"),
    enter_gap_ms: 600,
    submit_by_prompt_door: true,
    trust_markers: &[
        "do you trust the contents of this directory",
        "trust this folder?",
    ],
    start_banners: &[],
    setup_markers: &["hooks need review"],
    composer_state,
    composer_text,
};

fn composer_state(screen: &str, inspection: &Inspection) -> ComposerState {
    if has_paste_chip(&inspection.prompt_text) || has_paste_chip(&bottom_lines(screen, 6)) {
        return ComposerState::NotEmpty;
    }
    let lines: Vec<&str> = screen.lines().collect();
    let composer_end = composer_end(&lines);
    for (index, line) in lines[..composer_end].iter().enumerate().rev() {
        let trimmed = line.trim();
        if let Some(prompt_text) = trimmed.strip_prefix('›') {
            let prompt_text = prompt_text.trim();
            if prompt_text.is_empty()
                || prompt_text.eq_ignore_ascii_case("ask codex to do anything")
            {
                return if lines[index + 1..composer_end]
                    .iter()
                    .all(|line| line.trim().is_empty())
                {
                    ComposerState::Empty
                } else {
                    ComposerState::NotEmpty
                };
            }
            return ComposerState::NotEmpty;
        }
    }
    ComposerState::Unknown
}

/// Where the composer ends: at the model/status footer. All preceding lines are kept, including a long
/// draft whose prompt has scrolled above the tail.
fn composer_end(lines: &[&str]) -> usize {
    lines
        .iter()
        .rposition(|line| line.contains(" · ") && !line.contains("· ? for shortcuts"))
        .or_else(|| {
            lines
                .iter()
                .rposition(|line| line.contains("· ? for shortcuts"))
        })
        .unwrap_or(lines.len())
}

/// The text from the last `›` down to the status footer; a screen with no footer is not read.
fn composer_text(screen: &str) -> Option<String> {
    let lines: Vec<&str> = screen.lines().collect();
    let end = composer_end(&lines);
    if end == lines.len() {
        return None;
    }
    let start = lines[..end]
        .iter()
        .rposition(|line| line.trim_start().starts_with('›'))?;
    let mut text = lines[start].trim_start().trim_start_matches('›').to_owned();
    for line in &lines[start + 1..end] {
        text.push('\n');
        text.push_str(line);
    }
    Some(text)
}
