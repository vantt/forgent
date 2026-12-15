use crate::fgos::{FgosError, NeedAnswerRow};

/// (a) fgOS data source seam (tsk-3t9 D1) — the domain asks for rows
/// through this trait instead of importing `crate::fgos` directly.
pub trait QuestionSource {
    /// NEED ANSWER box source: the owner-question store's open questions.
    fn fetch_need_answer(&self) -> Result<Vec<NeedAnswerRow>, FgosError>;
}
