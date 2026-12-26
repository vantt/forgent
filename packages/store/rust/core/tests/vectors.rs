//! The bytes and the hash of an event are the same in every release: the shared vectors say which.
use fgos_store_core::envelope::{line, valid_timestamp, Envelope};
use serde_json::{json, Value};

fn vectors() -> Value {
    serde_json::from_str(include_str!(
        "../../../contracts/vectors/canonical-hash.v1.json"
    ))
    .unwrap()
}

fn base() -> Envelope {
    Envelope::parse(vectors()[0]["canonical"].as_str().unwrap().as_bytes()).unwrap()
}

#[test]
fn canonical_bytes_and_hashes_match_the_shared_vectors() {
    for v in vectors().as_array().unwrap() {
        let mut input = v
            .get("rawInput")
            .and_then(Value::as_str)
            .map(|raw| serde_json::from_str(raw).unwrap())
            .unwrap_or_else(|| v["input"].clone());
        input["h"] = v["h"].clone();
        let event: Envelope = serde_json::from_value(input).unwrap();
        assert_eq!(event.compute_hash().unwrap(), v["h"]);
        let mut without = serde_json::to_value(&event).unwrap();
        without.as_object_mut().unwrap().remove("h");
        assert_eq!(
            line(&without).unwrap(),
            v["canonicalWithoutHash"].as_str().unwrap().as_bytes()
        );
        let canonical = v["canonical"].as_str().unwrap().as_bytes();
        assert_eq!(event.canonical_line().unwrap(), canonical);
        assert_eq!(
            Envelope::parse(canonical)
                .unwrap()
                .canonical_line()
                .unwrap(),
            canonical
        );
        let mut tampered = event.clone();
        tampered.payload = json!({"tampered":true});
        assert!(tampered.validate().is_err());
        let mut own = event.clone();
        own.seen.insert(format!("{}:{}", own.origin, own.stream), 1);
        own.h = own.compute_hash().unwrap();
        assert!(own.validate().is_err());
    }
}

#[test]
fn only_the_canonical_framed_bytes_are_an_event() {
    let mut event = base();
    event.payload = json!({"x":1});
    event.h = event.compute_hash().unwrap();
    let raw = String::from_utf8(event.canonical_line().unwrap()).unwrap();
    let value = serde_json::to_value(&event).unwrap();
    let reordered = format!(
        "{{{}}}\n",
        value
            .as_object()
            .unwrap()
            .iter()
            .rev()
            .map(|(k, v)| format!("{}:{}", serde_json::to_string(k).unwrap(), v))
            .collect::<Vec<_>>()
            .join(",")
    );
    for altered in [
        raw.trim_end().to_owned(),
        format!(" {raw}"),
        raw.replace("\"seq\":1", "\"seq\":1.0"),
        raw.replace("{\"x\":1}", "{\"x\":0,\"x\":1}"),
        raw.replacen("{\"h\":", "{\"v\":4,\"h\":", 1),
        reordered,
    ] {
        assert!(Envelope::parse(altered.as_bytes()).is_err(), "{altered}");
    }
}

#[test]
fn a_name_outside_the_grammar_is_no_writer() {
    for bad in ["origin", "a:b", "ABCDEF0123456789abcdef0123456789ab", "a"] {
        let mut event = base();
        event.origin = bad.into();
        event.h = event.compute_hash().unwrap();
        assert!(event.validate().is_err(), "{bad}");
        let mut event = base();
        event.seen.insert(format!("{bad}:project"), 1);
        event.h = event.compute_hash().unwrap();
        assert!(event.validate().is_err(), "{bad}");
    }
}

#[test]
fn counters_past_the_exact_number_range_are_refused() {
    for field in ["seq", "schemaVersion", "seen"] {
        let mut event = base();
        match field {
            "seq" => event.seq = 9007199254740993,
            "schemaVersion" => event.schema_version = 9007199254740993,
            _ => {
                event.seen.insert("other:project".into(), 9007199254740993);
            }
        }
        event.h = event.compute_hash().unwrap();
        assert!(event.validate().is_err(), "{field}");
    }
}

#[test]
fn a_timestamp_is_fixed_width_and_a_date_of_the_calendar() {
    for valid in ["2024-02-29T23:59:59.999Z", "2000-02-29T00:00:00.000Z"] {
        assert!(valid_timestamp(valid));
    }
    for invalid in [
        "2026-02-29T00:00:00.000Z",
        "1900-02-29T00:00:00.000Z",
        "2026-10-18T24:00:00.000Z",
        "2026-10-18T00:00:00Z",
        "2026-13-01T00:00:00.000Z",
        "2026-01-00T00:00:00.000Z",
        "2026-10-18T00:00:00.000+00:00",
    ] {
        assert!(!valid_timestamp(invalid), "{invalid}");
    }
}
