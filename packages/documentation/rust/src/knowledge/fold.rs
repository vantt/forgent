//! The fold: one knowledge event at a time onto a view, every rule checked before anything changes. A refused
//! event changes nothing and stops a fold; a writer refuses it with the same message and appends nothing.
//!
//! Payloads are the JSON the events have always carried. A field read as text where the event wrote another JSON
//! type reads as JavaScript renders it (`undefined`, `null`, `5`), so the messages and the slot keys stay the ones
//! the stream's earlier readers produced.

use serde_json::{Map, Value};

use super::view::{
    Attest, Candidate, Doc, Handling, Handoff, HandoffDecision, Lifecycle, Lineage, Locate,
    Mention, Topic, TopicStatus, View,
};
use super::{EventKind, KnowledgeEvent, Refusal, RequestItems};

/// The one registered writing framework and its four modes: a closed set, grown only by a product decision.
pub const FRAMEWORKS: [&str; 1] = ["diataxis"];
pub const DIATAXIS_MODES: [&str; 4] = ["tutorial", "how-to", "reference", "explanation"];

/// Where a fold stopped: the event at `index` was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoldError {
    pub index: usize,
    pub refusal: Refusal,
}

/// Folds `events` in order onto an empty view. Events of other kinds pass untouched.
pub fn fold(events: &[KnowledgeEvent], items: &dyn RequestItems) -> Result<View, FoldError> {
    let mut view = View::default();
    for (index, event) in events.iter().enumerate() {
        apply(&mut view, event, items).map_err(|refusal| FoldError { index, refusal })?;
    }
    Ok(view)
}

/// Applies one event. An event of a kind the registry does not own changes nothing.
pub fn apply(
    view: &mut View,
    event: &KnowledgeEvent,
    items: &dyn RequestItems,
) -> Result<(), Refusal> {
    let Some(kind) = EventKind::parse(&event.event_type) else {
        return Ok(());
    };
    let p = Payload(event.payload.as_object());
    let ts = event.ts.as_str();
    match kind {
        EventKind::TopicRegister => topic_register(view, &p, ts),
        EventKind::TopicRename => topic_rename(view, &p, ts),
        EventKind::TopicSplit => topic_split(view, &p, ts),
        EventKind::TopicMerge => topic_merge(view, &p, ts),
        EventKind::TopicRetire => {
            let topic = view.topics.get_mut(&p.js("topicId")).ok_or_else(|| {
                refuse(format!(
                    "topic.retire: topic '{}' not found",
                    p.js("topicId")
                ))
            })?;
            topic.status = TopicStatus::Retired;
            topic.updated_at = ts.to_owned();
            Ok(())
        }
        EventKind::DocReserve => doc_reserve(view, &p, ts),
        EventKind::DocRegister => doc_register(view, &p, ts),
        EventKind::DocMarkRendered => {
            let id = existing_doc(view, &p, "doc.mark-rendered")?;
            let doc = &view.docs[&id];
            assert_topic_writable(view, &doc.topic_id, "doc.mark-rendered")?;
            if doc.doc_lifecycle != Lifecycle::Reserved {
                return Err(refuse(format!(
                    "doc.mark-rendered: doc '{id}' is '{}', must be 'reserved'",
                    doc.doc_lifecycle.as_str()
                )));
            }
            set_lifecycle(view, &id, Lifecycle::Provisional, ts);
            Ok(())
        }
        EventKind::DocPromote => doc_promote(view, &p, ts),
        EventKind::DocDemote => {
            let id = existing_doc(view, &p, "doc.demote")?;
            let doc = &view.docs[&id];
            assert_topic_writable(view, &doc.topic_id, "doc.demote")?;
            if doc.doc_lifecycle != Lifecycle::Active {
                return Err(refuse(format!(
                    "doc.demote: doc '{id}' is '{}', must be 'active'",
                    doc.doc_lifecycle.as_str()
                )));
            }
            set_lifecycle(view, &id, Lifecycle::Provisional, ts);
            Ok(())
        }
        EventKind::DocSupersede => doc_supersede(view, &p, ts),
        EventKind::DocRetire => {
            let id = existing_doc(view, &p, "doc.retire")?;
            set_lifecycle(view, &id, Lifecycle::Retired, ts);
            Ok(())
        }
        EventKind::DocAttest => doc_attest(view, &p, ts),
        EventKind::CaptureHandoff => capture_handoff(view, &p, ts, items),
        EventKind::DocPathMove => doc_path_move(view, &p, ts),
    }
}

fn refuse(message: String) -> Refusal {
    Refusal { message }
}

// ---------------------------------------------------------------------------------------------
// Topics

fn topic_register(view: &mut View, p: &Payload, ts: &str) -> Result<(), Refusal> {
    if !p.truthy("topicId") || !p.truthy("purposeSlug") {
        return Err(refuse(
            "topic.register requires topicId and purposeSlug".into(),
        ));
    }
    let topic_id = safe_slug(p.get("topicId"), "topic.register: topicId")?;
    let slug = safe_slug(p.get("purposeSlug"), "topic.register: purposeSlug")?;
    if let Some(existing) = view.topics.get(topic_id) {
        return Err(refuse(format!(
            "topic.register: topic '{topic_id}' already exists ({}) — register is create-only; use \"fgos topic rename\"/\"fgos topic split\"/\"fgos topic merge\" to change an existing topic.",
            status_str(existing.status)
        )));
    }
    let topic = new_topic(
        topic_id,
        slug,
        p,
        array_or(p.get("entities"), Vec::new()),
        None,
        ts,
    );
    view.topics.insert(topic_id.to_owned(), topic);
    Ok(())
}

fn topic_rename(view: &mut View, p: &Payload, ts: &str) -> Result<(), Refusal> {
    let key = p.js("topicId");
    if !view.topics.contains_key(&key) {
        return Err(refuse(format!("topic.rename: topic '{key}' not found")));
    }
    let new_slug = if p.truthy("newPurposeSlug") {
        Some(safe_slug(p.get("newPurposeSlug"), "topic.rename: newPurposeSlug")?.to_owned())
    } else {
        None
    };
    let topic = &mut view.topics[&key];
    let mut lineage = topic.lineage.take().unwrap_or_default();
    lineage.renamed_from = Some(topic.purpose_slug.clone());
    topic.lineage = Some(lineage);
    if let Some(slug) = new_slug {
        topic.purpose_slug = slug;
    }
    if p.truthy("newPurposeTitle") {
        topic.purpose_title = p.get("newPurposeTitle").cloned().unwrap_or(Value::Null);
    }
    topic.updated_at = ts.to_owned();
    Ok(())
}

fn topic_split(view: &mut View, p: &Payload, ts: &str) -> Result<(), Refusal> {
    let source = p.js("topicId");
    let old = view
        .topics
        .get(&source)
        .ok_or_else(|| refuse(format!("topic.split: old topic '{source}' not found")))?;
    if old.status != TopicStatus::Active {
        return Err(refuse(format!(
            "topic.split: source topic '{source}' is '{}', must be 'active'",
            status_str(old.status)
        )));
    }
    let successors = match p.get("newTopics") {
        Some(Value::Array(list)) if list.len() >= 2 => list,
        _ => {
            return Err(refuse(
                "topic.split requires at least 2 successor topics -- a single-successor split is a rename (\"fgos topic rename\"), not a split".into(),
            ))
        }
    };
    // The whole successor list is checked before anything moves: a successor equal to the source, repeated, or
    // already registered would overwrite a topic's history.
    let mut seen: Vec<&str> = Vec::new();
    let mut parsed = Vec::with_capacity(successors.len());
    for entry in successors {
        let nt = Payload(entry.as_object());
        if !nt.truthy("topicId") || !nt.truthy("purposeSlug") {
            return Err(refuse(
                "topic.split new topic requires topicId and purposeSlug".into(),
            ));
        }
        let id = safe_slug(nt.get("topicId"), "topic.split: successor topicId")?;
        let slug = safe_slug(nt.get("purposeSlug"), "topic.split: successor purposeSlug")?;
        if p.get("topicId").and_then(Value::as_str) == Some(id) {
            return Err(refuse(format!(
                "topic.split: successor topicId '{id}' cannot equal the source topicId"
            )));
        }
        if seen.contains(&id) {
            return Err(refuse(format!(
                "topic.split: successor topicId '{id}' listed more than once in newTopics"
            )));
        }
        seen.push(id);
        if let Some(existing) = view.topics.get(id) {
            return Err(refuse(format!(
                "topic.split: successor topicId '{id}' already exists ({}) -- topic ids are create-only",
                status_str(existing.status)
            )));
        }
        parsed.push((id, slug, nt));
    }
    // Every live doc under the source moves to exactly one successor: a role named by two successors, or by none,
    // is refused before anything moves.
    let mut assigned: Vec<(String, &str, &Value)> = Vec::new();
    for (id, _, nt) in &parsed {
        let Some(Value::Array(roles)) = nt.get("rolesToMove") else {
            continue;
        };
        for role in roles {
            let key = strict_key(role);
            if let Some((_, first, _)) = assigned.iter().find(|(k, _, _)| *k == key) {
                return Err(refuse(format!(
                    "topic.split: role '{}' is listed in more than one successor's rolesToMove (both '{first}' and '{id}') -- a role can only move to exactly one successor",
                    js(Some(role))
                )));
            }
            assigned.push((key, id, role));
        }
    }
    let stranded: Vec<String> = view
        .docs
        .values()
        .filter(|d| d.topic_id == source && d.doc_lifecycle.is_live())
        .filter(|d| {
            let key = strict_key(&Value::String(d.role.clone()));
            !assigned.iter().any(|(k, _, _)| *k == key)
        })
        .map(|d| format!("{} (role '{}')", d.doc_id, d.role))
        .collect();
    if !stranded.is_empty() {
        return Err(refuse(format!(
            "topic.split: {} live doc(s) under source topic '{source}' are not assigned to any successor's rolesToMove ({}) -- every live doc must move to a successor, or be explicitly retired/superseded first",
            stranded.len(),
            stranded.join(", ")
        )));
    }

    let old_entities = old.entities.clone();
    let old = &mut view.topics[&source];
    old.status = TopicStatus::Retired;
    old.updated_at = ts.to_owned();
    let old_docs: Vec<String> = view
        .docs
        .values()
        .filter(|d| d.topic_id == source)
        .map(|d| d.doc_id.clone())
        .collect();
    for (id, slug, nt) in parsed {
        let entities = array_or(nt.get("entities"), old_entities.clone());
        let lineage = Lineage {
            split_from: Some(source.clone()),
            ..Lineage::default()
        };
        let topic = new_topic(id, slug, &nt, entities, Some(lineage), ts);
        view.topics.insert(id.to_owned(), topic);
        if let Some(Value::Array(roles)) = nt.get("rolesToMove") {
            for doc_id in &old_docs {
                let doc = &mut view.docs[doc_id];
                if roles.iter().any(|r| r.as_str() == Some(doc.role.as_str())) {
                    doc.topic_id = id.to_owned();
                    doc.updated_at = ts.to_owned();
                }
            }
        }
    }
    Ok(())
}

fn topic_merge(view: &mut View, p: &Payload, ts: &str) -> Result<(), Refusal> {
    let sources = match p.get("sourceTopicIds") {
        Some(Value::Array(list)) if p.truthy("targetTopicId") => list,
        _ => {
            return Err(refuse(
                "topic.merge requires sourceTopicIds and targetTopicId".into(),
            ))
        }
    };
    let target = p.js("targetTopicId");
    let target_topic = view
        .topics
        .get(&target)
        .ok_or_else(|| refuse(format!("topic.merge: target topic '{target}' not found")))?;
    if target_topic.status != TopicStatus::Active {
        return Err(refuse(format!(
            "topic.merge: target topic '{target}' is '{}', must be 'active'",
            status_str(target_topic.status)
        )));
    }
    // The source list is checked before anything moves: a source equal to the target, repeated, unknown, or no
    // longer active.
    let target_value = p.get("targetTopicId");
    let mut seen: Vec<String> = Vec::new();
    let mut source_ids: Vec<String> = Vec::with_capacity(sources.len());
    for source in sources {
        let shown = js(Some(source));
        if Some(source) == target_value {
            return Err(refuse(format!(
                "topic.merge: source '{shown}' cannot equal targetTopicId"
            )));
        }
        let key = strict_key(source);
        if seen.contains(&key) {
            return Err(refuse(format!(
                "topic.merge: source '{shown}' listed more than once in sourceTopicIds"
            )));
        }
        seen.push(key);
        let topic = view
            .topics
            .get(&shown)
            .ok_or_else(|| refuse(format!("topic.merge: source topic '{shown}' not found")))?;
        if topic.status != TopicStatus::Active {
            return Err(refuse(format!(
                "topic.merge: source topic '{shown}' is '{}', must be 'active'",
                status_str(topic.status)
            )));
        }
        source_ids.push(shown);
    }
    // A merge moves docs without doc.register's slot check, so the role collision is caught here.
    let is_source = |topic_id: &str| sources.iter().any(|s| s.as_str() == Some(topic_id));
    let mut occupants: Vec<(&str, &str)> = Vec::new();
    for doc in view.docs.values() {
        if !doc.doc_lifecycle.is_live() {
            continue;
        }
        if target_value.and_then(Value::as_str) != Some(doc.topic_id.as_str())
            && !is_source(&doc.topic_id)
        {
            continue;
        }
        if let Some((_, prior)) = occupants.iter().find(|(role, _)| *role == doc.role) {
            if *prior != doc.doc_id {
                return Err(refuse(format!(
                    "topic.merge: role '{}' would have two live docs under target '{target}' after merge ('{prior}' and '{}') — supersede or retire one first.",
                    doc.role, doc.doc_id
                )));
            }
        }
        occupants.push((&doc.role, &doc.doc_id));
    }

    let target_topic = &mut view.topics[&target];
    let mut lineage = target_topic.lineage.take().unwrap_or_default();
    let mut merged = lineage.merged_from.take().unwrap_or_default();
    merged.extend(source_ids.iter().cloned());
    lineage.merged_from = Some(merged);
    target_topic.lineage = Some(lineage);
    target_topic.updated_at = ts.to_owned();
    let target_id = target_value
        .and_then(Value::as_str)
        .unwrap_or(&target)
        .to_owned();
    for (source, id) in sources.iter().zip(&source_ids) {
        let topic = &mut view.topics[id];
        topic.status = TopicStatus::Retired;
        topic.updated_at = ts.to_owned();
        for doc in view.docs.values_mut() {
            if source.as_str() == Some(doc.topic_id.as_str()) {
                doc.topic_id = target_id.clone();
                doc.updated_at = ts.to_owned();
            }
        }
    }
    Ok(())
}

fn new_topic(
    topic_id: &str,
    slug: &str,
    p: &Payload,
    entities: Vec<Value>,
    lineage: Option<Lineage>,
    ts: &str,
) -> Topic {
    Topic {
        topic_id: topic_id.to_owned(),
        purpose_slug: slug.to_owned(),
        purpose_title: p
            .non_null("purposeTitle")
            .cloned()
            .unwrap_or_else(|| Value::String(slug.to_owned())),
        entities,
        status: TopicStatus::Active,
        lineage,
        created_at: ts.to_owned(),
        updated_at: ts.to_owned(),
    }
}

fn status_str(status: TopicStatus) -> &'static str {
    match status {
        TopicStatus::Active => "active",
        TopicStatus::Retired => "retired",
    }
}

// ---------------------------------------------------------------------------------------------
// Docs

/// The fields reserve and register share, checked in the order the events always checked them.
struct Slot {
    topic_id: String,
    role: String,
    current_path: String,
}

fn slot(view: &View, p: &Payload, verb: &str) -> Result<Slot, Refusal> {
    if !p.truthy("topicId") || !p.truthy("role") || !p.truthy("currentPath") {
        return Err(refuse(format!(
            "{verb} requires topicId, role, and currentPath"
        )));
    }
    let topic_id = p.js("topicId");
    if !view.topics.contains_key(&topic_id) {
        return Err(refuse(format!(
            "{verb}: topicId \"{topic_id}\" is not registered — run \"fgos topic register\" first"
        )));
    }
    let role = safe_slug(p.get("role"), &format!("{verb}: role"))?.to_owned();
    let current_path = safe_doc_path(p.get("currentPath"), &format!("{verb}: currentPath"))?;
    assert_topic_writable(view, &topic_id, verb)?;
    Ok(Slot {
        topic_id,
        role,
        current_path,
    })
}

fn doc_reserve(view: &mut View, p: &Payload, ts: &str) -> Result<(), Refusal> {
    let s = slot(view, p, "doc.reserve")?;
    let (framework, mode) = framework_mode(
        p.non_null("framework")
            .unwrap_or(&Value::String("diataxis".into())),
        p.non_null("mode")
            .unwrap_or(&Value::String("explanation".into())),
        &s.role,
    )?;
    let id = doc_id_of(p, &s);
    if let Some(existing) = view.docs.get(&id) {
        return Err(refuse(format!(
            "doc.reserve: doc '{id}' already exists ({}) — reserve is create-only; use \"fgos doc register\" for an explicit update.",
            existing.doc_lifecycle.as_str()
        )));
    }
    assert_slot_available(view, &id, &s.topic_id, &s.role)?;
    assert_path_unique(view, &id, &s.current_path)?;
    view.docs.insert(
        id.clone(),
        Doc {
            doc_id: id,
            topic_id: s.topic_id,
            role: s.role,
            framework,
            mode,
            doc_lifecycle: Lifecycle::Reserved,
            current_path: s.current_path,
            aliases: Vec::new(),
            source_capture_ids: Vec::new(),
            created_at: ts.to_owned(),
            updated_at: ts.to_owned(),
            superseded_by: None,
        },
    );
    Ok(())
}

fn doc_register(view: &mut View, p: &Payload, ts: &str) -> Result<(), Refusal> {
    let s = slot(view, p, "doc.register")?;
    let id = doc_id_of(p, &s);
    let existing = view.docs.get(&id);
    if let Some(e) = existing {
        if e.topic_id != s.topic_id || e.role != s.role || e.current_path != s.current_path {
            return Err(refuse(format!(
                "doc.register: doc '{id}' already exists with topicId='{}', role='{}', currentPath='{}' — register cannot change a doc's identity or path. Use \"fgos topic split\"/\"fgos topic merge\" to change topicId/role (with lineage), or \"fgos doc move-path\" to change currentPath (preserves the old path as an alias).",
                e.topic_id, e.role, e.current_path
            )));
        }
    }
    // Re-registering a doc never moves its lifecycle, except the one bridge from a reserved slot to its first
    // draft: promote, supersede and retire are the only other ways a lifecycle moves.
    let asked = p.get("docLifecycle");
    let lifecycle = match existing {
        Some(e) => match asked {
            None => e.doc_lifecycle,
            Some(v) if v.as_str() == Some(e.doc_lifecycle.as_str()) => e.doc_lifecycle,
            Some(v)
                if e.doc_lifecycle == Lifecycle::Reserved && v.as_str() == Some("provisional") =>
            {
                Lifecycle::Provisional
            }
            Some(v) => {
                return Err(refuse(format!(
                    "doc.register: doc '{id}' already exists with docLifecycle='{}' — register cannot change lifecycle to '{}'; use \"fgos doc promote\"/\"fgos doc supersede\"/\"fgos doc retire\" instead.",
                    e.doc_lifecycle.as_str(),
                    js(Some(v))
                )))
            }
        },
        None => match p.non_null("docLifecycle") {
            None => Lifecycle::Provisional,
            Some(v) => v.as_str().and_then(Lifecycle::parse).ok_or_else(|| {
                refuse(format!("Invalid docLifecycle: '{}'", js(Some(v))))
            })?,
        },
    };
    let default_framework = Value::String(
        existing
            .map_or("diataxis", |e| e.framework.as_str())
            .to_owned(),
    );
    let default_mode = Value::String(
        existing
            .map_or("explanation", |e| e.mode.as_str())
            .to_owned(),
    );
    let (framework, mode) = framework_mode(
        p.non_null("framework").unwrap_or(&default_framework),
        p.non_null("mode").unwrap_or(&default_mode),
        &s.role,
    )?;
    if lifecycle == Lifecycle::Active {
        if let Some(active) = view.active_docs(&s.topic_id, &s.role).next() {
            if active.doc_id != id {
                return Err(refuse(format!(
                    "activeDoc({}, {}) already exists: '{}'",
                    s.topic_id, s.role, active.current_path
                )));
            }
        }
    }
    assert_slot_available(view, &id, &s.topic_id, &s.role)?;
    assert_path_unique(view, &id, &s.current_path)?;
    let aliases = array_or(
        p.get("aliases"),
        existing.map(|e| e.aliases.clone()).unwrap_or_default(),
    );
    let captures = array_or(
        p.get("sourceCaptureIds"),
        existing
            .map(|e| e.source_capture_ids.clone())
            .unwrap_or_default(),
    );
    let created_at = existing.map_or_else(|| ts.to_owned(), |e| e.created_at.clone());
    let (topic_id, role) = (s.topic_id.clone(), s.role.clone());
    view.docs.insert(
        id.clone(),
        Doc {
            doc_id: id,
            topic_id: s.topic_id,
            role: s.role,
            framework,
            mode,
            doc_lifecycle: lifecycle,
            current_path: s.current_path,
            aliases,
            source_capture_ids: captures,
            created_at,
            updated_at: ts.to_owned(),
            superseded_by: None,
        },
    );
    assert_active_cardinality(view, &topic_id, &role)
}

fn doc_promote(view: &mut View, p: &Payload, ts: &str) -> Result<(), Refusal> {
    let id = existing_doc(view, p, "doc.promote")?;
    let doc = &view.docs[&id];
    assert_topic_writable(view, &doc.topic_id, "doc.promote")?;
    if doc.doc_lifecycle == Lifecycle::Reserved {
        return Err(refuse(format!(
            "doc.promote: cannot promote doc '{id}' from 'reserved' state (must mark-rendered/provisional first)"
        )));
    }
    if doc.doc_lifecycle != Lifecycle::Provisional {
        return Err(refuse(format!(
            "doc.promote: doc '{id}' is in '{}' state, must be 'provisional'",
            doc.doc_lifecycle.as_str()
        )));
    }
    if let Some(active) = view.active_docs(&doc.topic_id, &doc.role).next() {
        if active.doc_id != id {
            return Err(refuse(format!(
                "doc.promote: activeDoc({}, {}) already exists: '{}'",
                doc.topic_id, doc.role, active.current_path
            )));
        }
    }
    set_lifecycle(view, &id, Lifecycle::Active, ts);
    Ok(())
}

fn doc_supersede(view: &mut View, p: &Payload, ts: &str) -> Result<(), Refusal> {
    let id = existing_doc(view, p, "doc.supersede")?;
    // supersededBy is a lineage pointer readers follow forward; one they could never resolve is refused here.
    let successor_id = if p.truthy("supersededBy") {
        let by = p.js("supersededBy");
        if p.get("supersededBy").and_then(Value::as_str) == Some(id.as_str()) {
            return Err(refuse(format!(
                "doc.supersede: doc '{id}' cannot be supersededBy itself"
            )));
        }
        let successor = view
            .docs
            .get(&by)
            .ok_or_else(|| refuse(format!("doc.supersede: supersededBy doc '{by}' not found")))?;
        if !successor.doc_lifecycle.is_live() {
            return Err(refuse(format!(
                "doc.supersede: supersededBy doc '{by}' is '{}' — must be a live doc, not another dead one",
                successor.doc_lifecycle.as_str()
            )));
        }
        let topic_status = view.topics.get(&successor.topic_id).map(|t| t.status);
        if topic_status != Some(TopicStatus::Active) {
            return Err(refuse(format!(
                "doc.supersede: supersededBy doc '{by}' is under topic '{}', which is '{}' (not active) — the successor's own topic must be active for any reader to ever resolve this pointer",
                successor.topic_id,
                topic_status.map_or("missing", status_str)
            )));
        }
        Some(by)
    } else {
        None
    };
    let doc = &mut view.docs[&id];
    if successor_id.is_some() {
        doc.superseded_by = successor_id;
    }
    doc.doc_lifecycle = Lifecycle::Superseded;
    doc.updated_at = ts.to_owned();
    Ok(())
}

fn doc_attest(view: &mut View, p: &Payload, ts: &str) -> Result<(), Refusal> {
    let id = existing_doc(view, p, "doc.attest")?;
    let doc = &view.docs[&id];
    // A retired or superseded doc is no longer its slot's authority: a capture attested to it would attach to a
    // doc nothing points at as current.
    if !doc.doc_lifecycle.is_live() {
        return Err(refuse(format!(
            "doc.attest: doc '{id}' is {}",
            doc.doc_lifecycle.as_str()
        )));
    }
    assert_topic_writable(view, &doc.topic_id, "doc.attest")?;
    let capture = match p.get("captureId") {
        Some(Value::String(s)) if !s.trim().is_empty() => s.clone(),
        _ => return Err(refuse("doc.attest requires captureId".into())),
    };
    let locate = p
        .get("locate")
        .map(|l| normalize_locate(l, "doc.attest", Some(&doc.current_path)))
        .transpose()?;
    let doc = &mut view.docs[&id];
    let captured = Value::String(capture.clone());
    if !doc.source_capture_ids.contains(&captured) {
        doc.source_capture_ids.push(captured);
    }
    doc.updated_at = ts.to_owned();
    if let Some(locate) = locate {
        view.attests_by_capture
            .entry(capture)
            .or_default()
            .push(Attest {
                doc_id: id,
                decision: "grow",
                locate,
                ts: ts.to_owned(),
            });
    }
    Ok(())
}

fn capture_handoff(
    view: &mut View,
    p: &Payload,
    ts: &str,
    items: &dyn RequestItems,
) -> Result<(), Refusal> {
    let mut texts = Vec::with_capacity(4);
    for label in ["captureId", "requestId", "claim", "material"] {
        texts.push(non_empty_text(
            p.get(label),
            &format!("capture.handoff requires {label}"),
        )?);
    }
    let [capture, request, claim, material]: [String; 4] = texts.try_into().expect("four texts");
    if !items.exists(&request) {
        return Err(refuse(format!(
            "capture.handoff: request item '{request}' is not an existing work item"
        )));
    }
    let decision = match p.get("decision") {
        None => HandoffDecision::Create,
        Some(v) if v.as_str() == Some("create") => HandoffDecision::Create,
        Some(v) if v.as_str() == Some("no-place") => HandoffDecision::NoPlace,
        Some(v) => {
            return Err(refuse(format!(
                "capture.handoff: decision must be create or no-place, got '{}'",
                js(Some(v))
            )))
        }
    };
    let locate = normalize_locate(
        p.get("locate").unwrap_or(&Value::Null),
        "capture.handoff",
        None,
    )?;
    view.handoffs_by_capture
        .entry(capture)
        .or_default()
        .push(Handoff {
            request_id: request,
            claim,
            material,
            decision,
            locate,
            ts: ts.to_owned(),
        });
    Ok(())
}

fn doc_path_move(view: &mut View, p: &Payload, ts: &str) -> Result<(), Refusal> {
    let id = existing_doc(view, p, "doc.path-move")?;
    if !p.truthy("newPath") {
        return Err(refuse("doc.path-move requires newPath".into()));
    }
    let new_path = safe_doc_path(p.get("newPath"), "doc.path-move: newPath")?;
    assert_path_unique(view, &id, &new_path)?;
    let doc = &mut view.docs[&id];
    let old = Value::String(doc.current_path.clone());
    if doc.current_path != new_path && !doc.aliases.contains(&old) {
        doc.aliases.push(old);
    }
    doc.current_path = new_path;
    doc.updated_at = ts.to_owned();
    Ok(())
}

/// The doc an event names: its `docId`, or the doc of `(topicId, role)` found by field (a split moves a doc's topic
/// and keeps its id), the live one first. Refused when no such doc exists.
fn existing_doc(view: &View, p: &Payload, verb: &str) -> Result<String, Refusal> {
    let id = resolve_doc_id(view, p).unwrap_or_else(|| "null".into());
    if view.docs.contains_key(&id) {
        Ok(id)
    } else {
        Err(refuse(format!("{verb}: doc '{id}' not found")))
    }
}

fn resolve_doc_id(view: &View, p: &Payload) -> Option<String> {
    if p.truthy("docId") {
        return Some(p.js("docId"));
    }
    if !p.truthy("topicId") || !p.truthy("role") {
        return None;
    }
    let (topic, role) = (p.get("topicId")?.as_str(), p.get("role")?.as_str());
    let mut matches = view
        .docs
        .values()
        .filter(|d| Some(d.topic_id.as_str()) == topic && Some(d.role.as_str()) == role);
    let first = matches.next()?;
    if first.doc_lifecycle.is_live() {
        return Some(first.doc_id.clone());
    }
    Some(
        matches
            .find(|d| d.doc_lifecycle.is_live())
            .unwrap_or(first)
            .doc_id
            .clone(),
    )
}

fn doc_id_of(p: &Payload, s: &Slot) -> String {
    match p.non_null("docId") {
        Some(v) => js(Some(v)),
        None => format!("{}:{}", s.topic_id, s.role),
    }
}

fn set_lifecycle(view: &mut View, id: &str, lifecycle: Lifecycle, ts: &str) {
    let doc = &mut view.docs[id];
    doc.doc_lifecycle = lifecycle;
    doc.updated_at = ts.to_owned();
}

// ---------------------------------------------------------------------------------------------
// Rules

/// The doc writes (reserve, register, mark-rendered, promote, demote, attest) never advance a doc under a retired
/// topic; supersede, retire and path-move are exits or relocations and pass.
fn assert_topic_writable(view: &View, topic_id: &str, verb: &str) -> Result<(), Refusal> {
    match view.topics.get(topic_id) {
        Some(t) if t.status == TopicStatus::Retired => Err(refuse(format!(
            "{verb}: topic '{topic_id}' is retired — no new doc content may be written into a retired topic; migrate this doc to a live topic (via \"fgos topic split\"/\"fgos topic merge\") first."
        ))),
        _ => Ok(()),
    }
}

/// One live doc per (topic, role) slot, whatever its lifecycle below retired: a second id for the slot is
/// refused until the first is retired or superseded.
fn assert_slot_available(view: &View, id: &str, topic_id: &str, role: &str) -> Result<(), Refusal> {
    match view.docs.values().find(|d| {
        d.doc_id != id && d.topic_id == topic_id && d.role == role && d.doc_lifecycle.is_live()
    }) {
        Some(d) => Err(refuse(format!(
            "doc slot ({topic_id}, {role}) is already occupied by doc '{}' ({}) — retire or supersede it first, or use \"fgos topic split\" to give the new doc its own topicId with lineage.",
            d.doc_id,
            d.doc_lifecycle.as_str()
        ))),
        None => Ok(()),
    }
}

/// A path names one non-retired doc, or resolving it would pick an arbitrary one.
fn assert_path_unique(view: &View, id: &str, path: &str) -> Result<(), Refusal> {
    match view.docs.values().find(|d| {
        d.doc_id != id && d.current_path == path && d.doc_lifecycle != Lifecycle::Retired
    }) {
        Some(d) => Err(refuse(format!(
            "currentPath \"{path}\" is already claimed by doc '{}' — currentPath must be unique among non-retired docs.",
            d.doc_id
        ))),
        None => Ok(()),
    }
}

fn assert_active_cardinality(view: &View, topic_id: &str, role: &str) -> Result<(), Refusal> {
    let count = view.active_docs(topic_id, role).count();
    if count > 1 {
        return Err(refuse(format!(
            "Invariant violation: activeDoc({topic_id}, {role}) count is {count}, max allowed is 1."
        )));
    }
    Ok(())
}

/// The framework must be registered, the mode one of its modes, and the role never a mode name.
fn framework_mode(
    framework: &Value,
    mode: &Value,
    role: &str,
) -> Result<(String, String), Refusal> {
    let Some(framework) = framework.as_str().filter(|f| FRAMEWORKS.contains(f)) else {
        return Err(refuse(format!(
            "Invalid framework: '{}' — registered frameworks are: {}.",
            js(Some(framework)),
            FRAMEWORKS.join(", ")
        )));
    };
    let Some(mode_text) = mode.as_str().filter(|m| DIATAXIS_MODES.contains(m)) else {
        return Err(refuse(format!(
            "Invalid mode: '{}' for framework 'diataxis' — valid modes are: {}.",
            js(Some(mode)),
            DIATAXIS_MODES.join(", ")
        )));
    };
    if DIATAXIS_MODES.contains(&role) {
        return Err(refuse(format!(
            "Invalid role: '{role}' — a role name must not equal a Diataxis mode name ({}).",
            DIATAXIS_MODES.join(", ")
        )));
    }
    Ok((framework.to_owned(), mode_text.to_owned()))
}

/// One path segment: a letter or digit, then letters, digits, `.`, `-` or `_`.
fn safe_slug<'a>(value: Option<&'a Value>, label: &str) -> Result<&'a str, Refusal> {
    let text = value.and_then(Value::as_str).filter(|s| {
        let mut chars = s.chars();
        chars.next().is_some_and(|c| c.is_ascii_alphanumeric())
            && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    });
    text.ok_or_else(|| {
        refuse(format!(
            "{label} must be a safe single path segment (letters/digits, then letters/digits/./-/_, never '/', '\\', or starting with '.'): got {}",
            json_text(value)
        ))
    })
}

/// A repository-relative path under `docs/` that cannot climb out of it.
fn safe_doc_path(value: Option<&Value>, label: &str) -> Result<String, Refusal> {
    let Some(path) = value.and_then(Value::as_str).filter(|s| !s.is_empty()) else {
        return Err(refuse(format!("{label} must be a non-empty string")));
    };
    let got = json_text(value);
    if path.contains('\\') {
        return Err(refuse(format!(
            "{label} must not contain backslashes: got {got}"
        )));
    }
    let bytes = path.as_bytes();
    if path.starts_with('/')
        || (bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':')
    {
        return Err(refuse(format!(
            "{label} must be repo-relative, never absolute: got {got}"
        )));
    }
    if !path.starts_with("docs/") {
        return Err(refuse(format!(
            "{label} must live under 'docs/': got {got}"
        )));
    }
    if path
        .split('/')
        .any(|seg| seg.is_empty() || seg == "." || seg == "..")
    {
        return Err(refuse(format!(
            "{label} must not contain '.', '..', or empty path segments: got {got}"
        )));
    }
    Ok(path.to_owned())
}

fn non_empty_text(value: Option<&Value>, message: &str) -> Result<String, Refusal> {
    match value {
        Some(Value::String(s)) if !s.trim().is_empty() => Ok(s.clone()),
        _ => Err(refuse(message.to_owned())),
    }
}

fn normalize_locate(locate: &Value, event: &str, grown: Option<&str>) -> Result<Locate, Refusal> {
    let Some(map) = locate.as_object() else {
        return Err(refuse(format!("{event} requires locate.query")));
    };
    let query = non_empty_text(map.get("query"), &format!("{event} requires locate.query"))?;
    let candidates = match map.get("candidates") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(list)) => list
            .iter()
            .enumerate()
            .map(|(i, c)| normalize_candidate(c, i, event, grown))
            .collect::<Result<_, _>>()?,
        Some(_) => {
            return Err(refuse(format!(
                "{event}: locate.candidates must be an array"
            )))
        }
    };
    let mentions = map
        .get("mentions")
        .map(|m| normalize_mentions(m, event))
        .transpose()?;
    Ok(Locate {
        query,
        candidates,
        places: map.get("places").cloned(),
        mentions,
    })
}

fn normalize_candidate(
    candidate: &Value,
    index: usize,
    event: &str,
    grown: Option<&str>,
) -> Result<Candidate, Refusal> {
    let Some(map) = candidate.as_object() else {
        return Err(refuse(format!(
            "{event}: locate.candidates[{index}] must be an object"
        )));
    };
    let path = non_empty_text(
        map.get("path"),
        &format!("{event}: locate.candidates[{index}] requires path"),
    )?;
    let why_not = map.get("why_not");
    // The grown candidate (attest only) is the attested doc itself and needs no reason.
    let is_grown = grown == Some(path.as_str()) && why_not.is_none();
    if !is_grown {
        non_empty_text(
            why_not,
            &format!("{event}: locate.candidates[{index}] requires why_not"),
        )?;
    }
    Ok(Candidate {
        path,
        section: map.get("section").cloned(),
        why_not: why_not.cloned(),
    })
}

fn normalize_mentions(mentions: &Value, event: &str) -> Result<Vec<Mention>, Refusal> {
    let Some(list) = mentions.as_array() else {
        return Err(refuse(format!("{event}: locate.mentions must be an array")));
    };
    list.iter()
        .enumerate()
        .map(|(i, mention)| {
            let Some(map) = mention.as_object() else {
                return Err(refuse(format!(
                    "{event}: locate.mentions[{i}] must be an object"
                )));
            };
            let path = non_empty_text(
                map.get("path"),
                &format!("{event}: locate.mentions[{i}] requires path"),
            )?;
            let Some(missed_by_search) = map.get("missedBySearch").and_then(Value::as_bool) else {
                return Err(refuse(format!(
                    "{event}: locate.mentions[{i}] ({path}) requires boolean missedBySearch"
                )));
            };
            let handling = map
                .get("handling")
                .and_then(Value::as_str)
                .and_then(|h| Handling::ALL.into_iter().find(|x| x.as_str() == h))
                .ok_or_else(|| {
                    refuse(format!(
                        "{event}: locate.mentions[{i}] ({path}) requires handling, one of {}",
                        Handling::ALL.map(Handling::as_str).join(", ")
                    ))
                })?;
            if handling == Handling::TooCommon {
                non_empty_text(
                    map.get("note"),
                    &format!(
                        "{event}: locate.mentions[{i}] ({path}) handling too-common requires note"
                    ),
                )?;
            }
            Ok(Mention {
                path,
                section: map.get("section").cloned(),
                missed_by_search,
                handling,
                note: map.get("note").cloned(),
            })
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Payload reading

/// An event payload; a payload that is not an object reads as one with no fields.
struct Payload<'a>(Option<&'a Map<String, Value>>);

impl<'a> Payload<'a> {
    /// The field as written; `None` when absent, `Some(Null)` when written as null.
    fn get(&self, key: &str) -> Option<&'a Value> {
        self.0.and_then(|m| m.get(key))
    }

    fn non_null(&self, key: &str) -> Option<&'a Value> {
        self.get(key).filter(|v| !v.is_null())
    }

    fn truthy(&self, key: &str) -> bool {
        match self.get(key) {
            None | Some(Value::Null) => false,
            Some(Value::Bool(b)) => *b,
            Some(Value::Number(n)) => n.as_f64().is_some_and(|f| f != 0.0),
            Some(Value::String(s)) => !s.is_empty(),
            Some(_) => true,
        }
    }

    fn js(&self, key: &str) -> String {
        js(self.get(key))
    }
}

/// A value as a JavaScript template literal renders it.
fn js(value: Option<&Value>) -> String {
    match value {
        None => "undefined".into(),
        Some(Value::Null) => "null".into(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Array(items)) => items
            .iter()
            .map(|v| {
                if v.is_null() {
                    String::new()
                } else {
                    js(Some(v))
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Some(Value::Object(_)) => "[object Object]".into(),
    }
}

/// A value as `JSON.stringify` renders it in a message.
fn json_text(value: Option<&Value>) -> String {
    value.map_or_else(|| "undefined".into(), Value::to_string)
}

/// A key that tells values apart the way strict equality does (`"5"` and `5` differ).
fn strict_key(value: &Value) -> String {
    value.to_string()
}

fn array_or(value: Option<&Value>, fallback: Vec<Value>) -> Vec<Value> {
    match value {
        Some(Value::Array(items)) => items.clone(),
        _ => fallback,
    }
}
