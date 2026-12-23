//! The shape check of `ask --input`. Every limit is read from `questions-input.v1.json` (embedded), which is
//! the rule authority; characters are counted, not bytes. A violation names the field and the rule.

use crate::facts::Facts;
use crate::record::{Boundary, Parts, QuestionOption, Recipient, Scope};
use crate::refusal::Refusal;
use crate::time::{parse_rfc3339_millis, parse_utc_instant_millis};
use serde_json::Value;
use std::sync::OnceLock;

const CONTRACT: &str = include_str!("../../contracts/questions-input.v1.json");

/// The checked input of `ask`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AskInput {
    pub to: Option<Recipient>,
    pub stage: String,
    pub reference: String,
    pub headline: String,
    pub blocks: String,
    pub migrated: bool,
    pub supersedes: Option<String>,
    pub deadline: Option<String>,
    pub boundary: Option<String>,
    pub parts: Parts,
}

impl AskInput {
    pub fn parsed_boundary(&self) -> Option<Boundary> {
        self.boundary.as_deref().and_then(Boundary::parse)
    }
}

struct Limits {
    stage_max: usize,
    headline_max: usize,
    what_max: usize,
    cause_max: usize,
    label_max: usize,
    options_max: usize,
    options_min_decided: usize,
    /// The rule `parts.default` breaks when a decision question omits it, worded by the contract itself.
    default_rule: String,
    discovery_stages: Vec<String>,
    boundaries: Vec<String>,
    /// The words of the command rule: an ask word followed by a program word asks the owner for a command.
    ask_words: Vec<String>,
    program_words: Vec<String>,
    machine_rule: String,
}

fn limits() -> &'static Limits {
    static LIMITS: OnceLock<Limits> = OnceLock::new();
    LIMITS.get_or_init(|| {
        let contract: Value =
            serde_json::from_str(CONTRACT).expect("questions-input.v1.json is valid JSON");
        let props = &contract["properties"];
        let parts = &props["parts"]["properties"];
        let max = |v: &Value| v["maxLength"].as_u64().expect("maxLength in the contract") as usize;
        let options = &parts["options"];
        let discovery_stages = contract["if"]["not"]["anyOf"][0]["properties"]["stage"]["enum"]
            .as_array()
            .expect("the discovery stages in the contract")
            .iter()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect();
        let boundaries = props["boundary"]["enum"]
            .as_array()
            .expect("boundary enum in the contract")
            .iter()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect();
        let command = &options["items"]["x-command-names-machine"];
        let words = |key: &str| {
            command[key]
                .as_array()
                .expect("the words of the command rule")
                .iter()
                .filter_map(|v| v.as_str().map(str::to_lowercase))
                .collect()
        };
        Limits {
            stage_max: max(&props["stage"]),
            headline_max: max(&props["headline"]),
            what_max: max(&parts["what"]),
            cause_max: max(&parts["cause"]),
            label_max: max(&options["items"]["properties"]["label"]),
            options_max: options["maxItems"].as_u64().expect("maxItems") as usize,
            options_min_decided: contract["$defs"]["decided"]["properties"]["parts"]["properties"]
                ["options"]["minItems"]
                .as_u64()
                .expect("minItems of a decision question")
                as usize,
            // The property's own `description` is the rule text a refusal names, so the wording lives in
            // the contract this check reads and nowhere else.
            default_rule: parts["default"]["description"]
                .as_str()
                .expect("a description on parts.default")
                .to_owned(),
            discovery_stages,
            boundaries,
            ask_words: words("askWords"),
            program_words: words("programWords"),
            machine_rule: command["rule"]
                .as_str()
                .expect("the text of the command rule")
                .to_owned(),
        }
    })
}

fn chars(text: &str) -> usize {
    text.chars().count()
}

/// The stage word a new question records: `shape`, for a caller who writes `exploring`, or `shaping` on a
/// `discussion:` ref. `shaping` on any other ref is a decision question and keeps its word.
fn recorded_stage<'a>(stage: &'a str, reference: &str) -> &'a str {
    match stage {
        "exploring" => "shape",
        "shaping" if reference.starts_with("discussion:") => "shape",
        other => other,
    }
}

/// Whether a question falls under the discovery exception in `questions-input.v1.json` (discovery or
/// shape stages, the old words `exploring` and `shaping` on a `discussion:` ref, or `migrated`). Such a question is not a decision
/// question and never carries a deadline or defaults.
pub(crate) fn is_exempt(stage: &str, reference: &str, migrated: bool) -> bool {
    let limits = limits();
    migrated
        || limits.discovery_stages.iter().any(|d| d == stage)
        || (stage == "shaping" && reference.starts_with("discussion:"))
}

/// A string field: absent is `None`; present but not text is a shape error.
fn text_of<'a>(object: &'a Value, key: &str, path: &str) -> Result<Option<&'a str>, Refusal> {
    match object.get(key) {
        None => Ok(None),
        Some(Value::String(text)) => Ok(Some(text)),
        Some(_) => Err(Refusal::incomplete(
            format!("{path}{key} is not text"),
            Vec::new(),
        )),
    }
}

/// A required, non-empty text: absent is `parts-incomplete`, empty is `question-unclear`.
fn required<'a>(
    object: &'a Value,
    key: &str,
    path: &str,
    missing: &mut Vec<String>,
) -> Result<Option<&'a str>, Refusal> {
    match text_of(object, key, path)? {
        None => {
            missing.push(format!("{path}{key}"));
            Ok(None)
        }
        Some("") => Err(Refusal::unclear(
            format!("{path}{key}"),
            "must not be empty",
        )),
        Some(text) => Ok(Some(text)),
    }
}

fn at_most(field: &str, text: &str, max: usize) -> Result<(), Refusal> {
    if chars(text) > max {
        return Err(Refusal::unclear(field, format!("at most {max} characters")));
    }
    Ok(())
}

fn deny_unknown(object: &Value, allowed: &[&str], path: &str) -> Result<(), Refusal> {
    let map = object
        .as_object()
        .ok_or_else(|| Refusal::incomplete(format!("{path} is not an object"), Vec::new()))?;
    for key in map.keys() {
        if !allowed.contains(&key.as_str()) {
            return Err(Refusal::incomplete(
                format!("{path}{key} is not a field of questions-input.v1.json"),
                Vec::new(),
            ));
        }
    }
    Ok(())
}

fn option_of(value: &Value, index: usize, limits: &Limits) -> Result<QuestionOption, Refusal> {
    let path = format!("parts.options[{index}].");
    deny_unknown(
        value,
        &["label", "does", "gain", "harm", "cost", "recommended"],
        &path,
    )?;
    let mut missing = Vec::new();
    let mut get = |key| required(value, key, &path, &mut missing);
    let (label, does, gain, harm, cost) = (
        get("label")?,
        get("does")?,
        get("gain")?,
        get("harm")?,
        get("cost")?,
    );
    if !missing.is_empty() {
        return Err(Refusal::incomplete(
            format!("option {index} lacks {}", missing.join(", ")),
            missing,
        ));
    }
    let label = label.unwrap_or_default();
    at_most(&format!("{path}label"), label, limits.label_max)?;
    let recommended = match value.get("recommended") {
        None => None,
        Some(Value::Bool(flag)) => Some(*flag),
        Some(_) => {
            return Err(Refusal::incomplete(
                format!("{path}recommended is not a boolean"),
                Vec::new(),
            ))
        }
    };
    let own = |text: Option<&str>| text.unwrap_or_default().to_owned();
    Ok(QuestionOption {
        label: label.to_owned(),
        does: own(does),
        gain: own(gain),
        harm: own(harm),
        cost: own(cost),
        recommended,
    })
}

/// The byte offsets where `word` stands as a whole word in `text`: letters, digits, `-` and `_` belong to a
/// word, so a name inside a longer one does not count.
fn whole_words<'a>(text: &'a str, word: &'a str) -> impl Iterator<Item = usize> + 'a {
    let inside = |c: char| c.is_alphanumeric() || c == '-' || c == '_';
    text.match_indices(word)
        .map(|(at, _)| at)
        .filter(move |&at| {
            !text[..at].chars().next_back().is_some_and(inside)
                && !text[at + word.len()..].chars().next().is_some_and(inside)
        })
}

/// Whether what follows a program word is an argument of it, not the end of the field or of the clause.
fn has_argument(rest: &str) -> bool {
    rest.starts_with(char::is_whitespace)
        && rest
            .trim_start()
            .chars()
            .next()
            .is_some_and(|c| !"\0,;:!?()]}\u{2013}\u{2014}".contains(c))
}

/// An option that asks for a command names a known machine. The option's texts are read as one, separated so
/// that a program word ending one field takes no argument from the next.
fn names_its_machine(
    facts: &dyn Facts,
    option: &QuestionOption,
    index: usize,
    limits: &Limits,
) -> Result<(), Refusal> {
    let text = [
        &option.label,
        &option.does,
        &option.gain,
        &option.harm,
        &option.cost,
    ]
    .map(|field| field.to_lowercase())
    .join("\0");
    let Some(asked) = limits
        .ask_words
        .iter()
        .filter_map(|word| whole_words(&text, word).next())
        .min()
    else {
        return Ok(());
    };
    let commands = limits.program_words.iter().any(|word| {
        whole_words(&text, word).any(|at| at > asked && has_argument(&text[at + word.len()..]))
    });
    if !commands {
        return Ok(());
    }
    let names = facts.machine_names();
    let named = names
        .iter()
        .any(|name| !name.is_empty() && whole_words(&text, &name.to_lowercase()).next().is_some());
    if named {
        return Ok(());
    }
    Err(Refusal::unclear(
        format!("parts.options[{index}]"),
        format!("{} {}", limits.machine_rule, names.join(", ")),
    ))
}

/// Checks `input` against `questions-input.v1.json`. `parts-incomplete` for an absent required part or a
/// value of the wrong type; `question-unclear` naming the field and the rule for a measurable rule broken.
pub fn check(facts: &dyn Facts, input: &Value) -> Result<AskInput, Refusal> {
    let limits = limits();
    deny_unknown(
        input,
        &[
            "stage",
            "to",
            "ref",
            "headline",
            "blocks",
            "migrated",
            "supersedes",
            "deadline",
            "boundary",
            "parts",
        ],
        "",
    )?;
    let to = input.get("to").map(|to| recipient(facts, to)).transpose()?;
    let mut missing = Vec::new();
    let stage = required(input, "stage", "", &mut missing)?;
    let reference = required(input, "ref", "", &mut missing)?;
    let headline = required(input, "headline", "", &mut missing)?;
    let blocks = match text_of(input, "blocks", "")? {
        None | Some("") => return Err(Refusal::unclear("blocks", "must be present")),
        Some(text) => text,
    };
    let parts = input.get("parts");
    if parts.is_none() {
        missing.push("parts".into());
    }
    let parts_value = parts.unwrap_or(&Value::Null);
    let (what, cause, allows, forbids);
    if parts.is_some() {
        deny_unknown(
            parts_value,
            &[
                "what",
                "cause",
                "options",
                "recommendation",
                "default",
                "scope",
            ],
            "parts.",
        )?;
        what = required(parts_value, "what", "parts.", &mut missing)?;
        cause = required(parts_value, "cause", "parts.", &mut missing)?;
        let scope = parts_value.get("scope");
        match scope {
            None => {
                missing.push("parts.scope".into());
                (allows, forbids) = (None, None);
            }
            Some(scope) => {
                deny_unknown(scope, &["allows", "forbids"], "parts.scope.")?;
                allows = required(scope, "allows", "parts.scope.", &mut missing)?;
                forbids = required(scope, "forbids", "parts.scope.", &mut missing)?;
            }
        }
    } else {
        (what, cause, allows, forbids) = (None, None, None, None);
    }
    let migrated = match input.get("migrated") {
        None => false,
        Some(Value::Bool(flag)) => *flag,
        Some(_) => {
            return Err(Refusal::incomplete("migrated is not a boolean", Vec::new()));
        }
    };
    let supersedes = match text_of(input, "supersedes", "")? {
        None => None,
        Some(id) if valid_id(id) => Some(id.to_owned()),
        Some(_) => return Err(Refusal::unclear("supersedes", "a question id (q-...)")),
    };
    let deadline_raw = text_of(input, "deadline", "")?;
    let boundary_raw = text_of(input, "boundary", "")?;
    let exempt = is_exempt(
        stage.unwrap_or_default(),
        reference.unwrap_or_default(),
        migrated,
    );
    let options_value = parts_value.get("options");
    let recommendation = text_of(parts_value, "recommendation", "parts.")?;
    let default = text_of(parts_value, "default", "parts.")?;
    if parts.is_some() && !exempt {
        if options_value.is_none() {
            missing.push("parts.options".into());
        }
        if recommendation.is_none() {
            missing.push("parts.recommendation".into());
        }
    }
    if !missing.is_empty() {
        return Err(Refusal::incomplete(
            format!("required parts are absent: {}", missing.join(", ")),
            missing,
        ));
    }
    // A default that says nothing is not a default, whatever the stage: the contract gives the field
    // `minLength: 1`, and text of spaces passes a length check while saying nothing to the owner.
    if default.is_some_and(|text| text.trim().is_empty()) {
        return Err(Refusal::unclear("parts.default", "must not be empty"));
    }
    let (stage, reference, headline) = (
        stage.unwrap_or_default(),
        reference.unwrap_or_default(),
        headline.unwrap_or_default(),
    );
    at_most("stage", stage, limits.stage_max)?;
    at_most("headline", headline, limits.headline_max)?;
    if headline.contains(['\r', '\n']) {
        return Err(Refusal::unclear("headline", "one line"));
    }
    let (what, cause) = (what.unwrap_or_default(), cause.unwrap_or_default());
    at_most("parts.what", what, limits.what_max)?;
    at_most("parts.cause", cause, limits.cause_max)?;
    let mut options = Vec::new();
    if let Some(list) = options_value {
        let list = list
            .as_array()
            .ok_or_else(|| Refusal::incomplete("parts.options is not a list", Vec::new()))?;
        if list.len() > limits.options_max {
            return Err(Refusal::unclear(
                "parts.options",
                format!("at most {} options", limits.options_max),
            ));
        }
        for (index, item) in list.iter().enumerate() {
            let option = option_of(item, index, limits)?;
            if !migrated {
                names_its_machine(facts, &option, index, limits)?;
            }
            options.push(option);
        }
    }
    if !exempt {
        if options.len() < limits.options_min_decided {
            return Err(Refusal::unclear(
                "parts.options",
                format!(
                    "{}-{} options",
                    limits.options_min_decided, limits.options_max
                ),
            ));
        }
        if options
            .iter()
            .filter(|o| o.recommended == Some(true))
            .count()
            != 1
        {
            return Err(Refusal::unclear(
                "parts.options",
                "exactly one option recommended",
            ));
        }
        if recommendation == Some("") {
            return Err(Refusal::unclear(
                "parts.recommendation",
                "must not be empty",
            ));
        }
        match default {
            Some(_) => {}
            None => {
                return Err(Refusal::unclear(
                    "parts.default",
                    limits.default_rule.as_str(),
                ))
            }
        }
    }
    if deadline_raw.is_some() && boundary_raw.is_some() {
        return Err(Refusal::unclear(
            "deadline",
            "deadline and boundary exclude each other",
        ));
    }
    let deadline = match deadline_raw {
        None => None,
        Some(_) if exempt || options.is_empty() => {
            return Err(Refusal::unclear(
                "deadline",
                "allowed only on a decision question",
            ));
        }
        Some(text) => {
            let instant = parse_utc_instant_millis(text)
                .ok_or_else(|| Refusal::unclear("deadline", "must be an RFC 3339 UTC instant"))?;
            let now = parse_rfc3339_millis(&facts.now()).ok_or_else(|| {
                Refusal::unclear("deadline", "cannot compare against current time")
            })?;
            if instant <= now {
                return Err(Refusal::unclear("deadline", "must be later than now"));
            }
            Some(text.to_owned())
        }
    };
    let boundary = match boundary_raw {
        None => None,
        Some(_) if exempt || options.is_empty() => {
            return Err(Refusal::unclear(
                "boundary",
                "allowed only on a decision question",
            ));
        }
        Some(text) => {
            if !limits.boundaries.iter().any(|allowed| allowed == text)
                || Boundary::parse(text).is_none()
            {
                return Err(Refusal::unclear(
                    "boundary",
                    format!("must be one of: {}", limits.boundaries.join(", ")),
                ));
            }
            Some(text.to_owned())
        }
    };
    Ok(AskInput {
        to,
        stage: recorded_stage(stage, reference).to_owned(),
        reference: reference.to_owned(),
        headline: headline.to_owned(),
        blocks: blocks.to_owned(),
        migrated,
        supersedes,
        deadline,
        boundary,
        parts: Parts {
            what: what.to_owned(),
            cause: cause.to_owned(),
            options,
            recommendation: recommendation.unwrap_or_default().to_owned(),
            default: default.map(str::to_owned),
            scope: Scope {
                allows: allows.unwrap_or_default().to_owned(),
                forbids: forbids.unwrap_or_default().to_owned(),
            },
        },
    })
}

/// Parse a logical address. Identity owns its qualified role aliases; unqualified
/// human-workflow roles (such as `approver`) are lower-case slugs, not display names.
pub fn recipient(facts: &dyn Facts, value: &Value) -> Result<Recipient, Refusal> {
    let recipient: Recipient = serde_json::from_value(value.clone()).map_err(|_| {
        Refusal::new(
            "recipient-invalid",
            "to must be a role or a scheme-qualified party, not a person's name",
        )
    })?;
    let slug = |s: &str| {
        s.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
            && s.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    let valid = match &recipient {
        Recipient::Role { reference } => facts.role_problem(reference).is_none(),
        Recipient::Party { reference } => reference.split_once(':').is_some_and(|(scheme, id)| {
            slug(scheme)
                && !id.is_empty()
                && id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        }),
    };
    if valid {
        Ok(recipient)
    } else {
        Err(Refusal::new(
            "recipient-invalid",
            "to must identify a logical role or scheme:party-id, never a display name",
        ))
    }
}

/// `q-` and lowercase letters or digits, as `question-event-payloads.v1.json` says.
pub fn valid_id(id: &str) -> bool {
    id.strip_prefix("q-").is_some_and(|rest| {
        !rest.is_empty()
            && rest
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    })
}
