//! The fold rules this program hands the store: each owner's own fold, kept as rows. The store keeps the rows and
//! says what is new; what an event means stays in the owner's crate.

use fgos_human_gate::log as gate;
use fgos_questions::store as questions;
use fgos_store_core::{
    envelope::Envelope,
    error::{Error, ErrorCode},
    ledger::LedgerId,
    state::{FieldValue, FoldRule, Row, Rows},
};
use fgos_work_item::model::{event::Event, kept};
use serde_json::{json, Value};

pub const WORK_ITEM_FOLD: &str = "view";
pub const QUESTIONS_FOLD: &str = "questions";
pub const GATE_FOLD: &str = "subjects";

fn broken(error: impl std::fmt::Display) -> Error {
    Error::new(ErrorCode::StoreIntegrity, error.to_string())
}

/// One rule: its ledger, the fold it keeps and what one event does to the rows.
struct Rule {
    ledger: LedgerId,
    name: &'static str,
    apply: fn(&mut dyn Rows, &Envelope) -> Result<(), Error>,
}

impl FoldRule for Rule {
    fn ledger(&self) -> &LedgerId {
        &self.ledger
    }
    fn name(&self) -> &str {
        self.name
    }
    fn rule_version(&self) -> u32 {
        // The work-item fold reads a discussion under either form of its address, and keeps an item's intent: rows an
        // older release folded hold none.
        if self.name == WORK_ITEM_FOLD {
            3
        } else {
            1
        }
    }
    fn apply(&self, rows: &mut dyn Rows, event: &Envelope) -> Result<(), Error> {
        (self.apply)(rows, event)
    }
}

/// The work-item event an envelope holds: its payload with the type back as the `kind` it was written from.
pub fn work_item_event(event_type: &str, payload: Value) -> Result<Event, serde_json::Error> {
    let mut payload = payload;
    if let Value::Object(map) = &mut payload {
        map.insert("kind".to_owned(), Value::String(event_type.to_owned()));
    }
    serde_json::from_value(payload)
}

fn work_item(rows: &mut dyn Rows, envelope: &Envelope) -> Result<(), Error> {
    if !envelope.event_type.starts_with("work-item.") {
        return Ok(());
    }
    let changed = match work_item_event(&envelope.event_type, envelope.payload.clone()) {
        Ok(event) => kept::apply_kept(
            &mut |key| {
                rows.get(key)
                    .map(|row| row.map(|row| row.value))
                    .map_err(|e| {
                        fgos_work_item::Refusal::new("store-read-failed")
                            .with("detail", e.to_string())
                    })
            },
            &event,
        )
        .map_err(|e| broken(format!("{e:?}")))?,
        Err(e) => vec![kept::unreadable_row(&envelope.h, &e.to_string())],
    };
    for row in changed {
        let mut fields = vec![
            ("kind", FieldValue::Text(row.kind.to_owned())),
            ("open", FieldValue::Boolean(row.open)),
        ];
        fields.extend(row.status.map(|s| ("status", FieldValue::Text(s))));
        fields.extend(row.area.map(|a| ("area", FieldValue::Text(a))));
        rows.put(Row {
            key: row.key,
            value: row.value,
            fields: fields
                .into_iter()
                .map(|(name, value)| (name.to_owned(), value))
                .collect(),
        });
    }
    Ok(())
}

/// The next number of the order rows were first written in.
fn next_order(rows: &mut dyn Rows) -> Result<i64, Error> {
    let next = rows
        .get("n")?
        .and_then(|row| row.value.as_i64())
        .unwrap_or(0)
        + 1;
    rows.put(Row {
        key: "n".into(),
        value: json!(next),
        fields: Default::default(),
    });
    Ok(next)
}

fn question_row(order: i64, question: &questions::Question) -> Result<Row, Error> {
    let state = serde_json::to_value(question.state).map_err(broken)?;
    Ok(Row {
        key: format!("q:{}", question.asked.id),
        value: json!({"order": order, "question": question}),
        fields: [
            (
                "state".to_owned(),
                FieldValue::Text(state.as_str().unwrap_or_default().to_owned()),
            ),
            (
                "open".to_owned(),
                FieldValue::Boolean(question.state == questions::State::Open),
            ),
            ("order".to_owned(), FieldValue::Integer(order)),
        ]
        .into(),
    })
}

/// The order and question a kept row holds; `None` for the counter.
pub fn kept_question(value: &Value) -> Option<(i64, questions::Question)> {
    Some((
        value.get("order")?.as_i64()?,
        serde_json::from_value(value.get("question")?.clone()).ok()?,
    ))
}

fn question(rows: &mut dyn Rows, envelope: &Envelope) -> Result<(), Error> {
    let Some(id) = envelope.payload.get("id").and_then(Value::as_str) else {
        return Ok(());
    };
    let held = rows
        .get(&format!("q:{id}"))?
        .map(|row| kept_question(&row.value).ok_or_else(|| broken("unreadable question row")))
        .transpose()?;
    let order = held.as_ref().map(|(order, _)| *order);
    let mut fold = questions::Fold::from_questions(held.map(|(_, question)| question));
    fold.apply(&questions::LoggedEvent {
        event_type: envelope.event_type.clone(),
        payload: envelope.payload.clone(),
    });
    let Some(question) = fold.get(id) else {
        return Ok(());
    };
    let order = match order {
        Some(order) => order,
        None => next_order(rows)?,
    };
    rows.put(question_row(order, question)?);
    Ok(())
}

/// The key of the row holding the gate events of one subject.
pub fn subject_key(subject: &fgos_human_gate::subject::Subject) -> String {
    let kind = serde_json::to_value(subject.kind).unwrap_or(Value::Null);
    format!(
        "s:{}:{}",
        kind.as_str().unwrap_or_default(),
        subject.reference
    )
}

/// The events a kept subject row holds, with the order the subject first appeared in.
pub fn kept_subject(value: &Value) -> Option<(i64, Vec<gate::LoggedEvent>)> {
    let text = |event: &Value, key: &str| event.get(key).and_then(Value::as_str).map(str::to_owned);
    let events = value
        .get("events")?
        .as_array()?
        .iter()
        .map(|event| {
            Some(gate::LoggedEvent {
                event_type: text(event, "eventType")?,
                payload: event.get("payload")?.clone(),
                writer: text(event, "writer"),
                origin: text(event, "origin"),
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some((value.get("order")?.as_i64()?, events))
}

fn gate_event(rows: &mut dyn Rows, envelope: &Envelope) -> Result<(), Error> {
    let logged = gate::LoggedEvent {
        event_type: envelope.event_type.clone(),
        payload: envelope.payload.clone(),
        writer: Some(envelope.src.clone()),
        origin: Some(envelope.origin.clone()),
    };
    let Some(parsed) = gate::Event::parse(&logged) else {
        return Ok(());
    };
    let key = subject_key(parsed.subject());
    let (order, mut events) = match rows.get(&key)? {
        Some(row) => {
            let value = &row.value;
            let order = value["order"].as_i64().ok_or_else(|| broken("no order"))?;
            let events = value["events"]
                .as_array()
                .ok_or_else(|| broken("no events"))?;
            (order, events.clone())
        }
        None => (next_order(rows)?, Vec::new()),
    };
    events.push(json!({
        "eventType": logged.event_type, "payload": logged.payload,
        "writer": logged.writer, "origin": logged.origin,
    }));
    rows.put(Row {
        key,
        value: json!({"order": order, "events": events}),
        fields: [("order".to_owned(), FieldValue::Integer(order))].into(),
    });
    Ok(())
}

/// The fold holding the documentation events of a ledger, in its order.
pub const DOCUMENTATION_FOLD: &str = "documentation";

/// The documentation registry is judged against the work items as it is folded, so what is kept is the events it
/// folds and no other: a read takes those and not the whole ledger they are in.
fn documentation(rows: &mut dyn Rows, envelope: &Envelope) -> Result<(), Error> {
    let kind = envelope.event_type.as_str();
    if !(kind.starts_with("doc.")
        || kind.starts_with("topic.")
        || kind == "capture.handoff"
        || kind == "work.add"
        || kind == "work.outcome")
    {
        return Ok(());
    }
    let next = next_order(rows)?;
    rows.put(Row {
        key: format!("e:{next:012}"),
        value: serde_json::to_value(envelope).map_err(broken)?,
        fields: Default::default(),
    });
    Ok(())
}

/// Every rule, one per declared fold.
pub fn rules() -> Result<Vec<Box<dyn FoldRule>>, Error> {
    let rule = |ledger: &str, name, apply| -> Result<Box<dyn FoldRule>, Error> {
        Ok(Box::new(Rule {
            ledger: LedgerId::parse(ledger)?,
            name,
            apply,
        }))
    };
    let mut rules = vec![
        rule("project:work-item", WORK_ITEM_FOLD, work_item)?,
        rule(fgos_questions::record::STREAM, QUESTIONS_FOLD, question)?,
        rule(gate::STREAM, GATE_FOLD, gate_event)?,
        rule("project", DOCUMENTATION_FOLD, documentation)?,
        rule("project:documentation", DOCUMENTATION_FOLD, documentation)?,
    ];
    rules.extend(fgos_choice_event_log::rules()?);
    rules.extend(fgos_fleet_coordination::record::rules()?);
    rules.extend(fgos_supervision::kept::rules()?);
    Ok(rules)
}
